// Extrator de Audio do YouTube 1.2 - GUI nativa Win32 (GDI + GDI+ para formas), acrilico escuro.
// Sem crates externos. Usa yt-dlp.exe + ffmpeg.exe + deno.exe da pasta "bin" ao lado do executavel.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::ffi::c_void;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex};
use std::thread;

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type HFONT = *mut c_void;
type HMENU = *mut c_void;
type HDC = *mut c_void;
type HGDIOBJ = *mut c_void;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TIMER_TASK: usize = 1;
const TIMER_HOVER: usize = 2;

const ID_URL: i32 = 101;
const ID_LOG: i32 = 501;

// window style
const WS_OVERLAPPED: u32 = 0;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_READONLY: u32 = 0x0800;

// messages
const WM_SETFONT: u32 = 0x0030;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_PRINTCLIENT: u32 = 0x0318;
const WM_CLOSE: u32 = 0x0010;
const WM_KEYDOWN: u32 = 0x0100;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_SETCURSOR: u32 = 0x0020;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_DESTROY: u32 = 0x0002;
const EM_SETSEL: u32 = 0x00B1;
const EM_SCROLLCARET: u32 = 0x00B7;

// drawtext
const DT_LEFT: u32 = 0x0000;
const DT_CENTER: u32 = 0x0001;
const DT_RIGHT: u32 = 0x0002;
const DT_VCENTER: u32 = 0x0004;
const DT_WORDBREAK: u32 = 0x0010;
const DT_SINGLELINE: u32 = 0x0020;
const DT_CALCRECT: u32 = 0x0400;
const DT_NOPREFIX: u32 = 0x0800;
const DT_END_ELLIPSIS: u32 = 0x8000;

// GDI+
const GDIP_FILLMODE_WINDING: i32 = 0;
const GDIP_SMOOTHING_ANTIALIAS: i32 = 4;
const GDIP_PIXELOFFSET_HALF: i32 = 4;
const GDIP_UNIT_PIXEL: i32 = 2;

// ---------------------------------------------------------------- FFI

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: i32,
    rc_paint: RECT,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wndproc: Option<unsafe extern "system" fn(HWND, u32, usize, isize) -> isize>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct OPENFILENAMEW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: HINSTANCE,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: isize,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

const OFN_EXPLORER: u32 = 0x0008_0000;
const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_HIDEREADONLY: u32 = 0x0000_0004;

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        inst: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    fn ShowWindow(h: HWND, cmd: i32) -> i32;
    fn UpdateWindow(h: HWND) -> i32;
    fn GetMessageW(m: *mut MSG, h: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(m: *const MSG) -> i32;
    fn DispatchMessageW(m: *const MSG) -> isize;
    fn DefWindowProcW(h: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn PostQuitMessage(code: i32);
    fn SendMessageW(h: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn SetWindowTextW(h: HWND, s: *const u16) -> i32;
    fn GetWindowTextW(h: HWND, buf: *mut u16, cap: i32) -> i32;
    fn GetWindowTextLengthW(h: HWND) -> i32;
    fn GetDlgItem(h: HWND, id: i32) -> HWND;
    fn SetTimer(h: HWND, id: usize, ms: u32, f: Option<unsafe extern "system" fn(HWND, u32, usize, u32)>) -> usize;
    fn KillTimer(h: HWND, id: usize) -> i32;
    fn MessageBoxW(h: HWND, text: *const u16, cap: *const u16, ty: u32) -> i32;
    fn MessageBeep(ty: u32) -> i32;
    fn LoadCursorW(inst: HINSTANCE, name: *const u16) -> HCURSOR;
    fn LoadIconW(inst: HINSTANCE, name: *const u16) -> HICON;
    fn AdjustWindowRectEx(r: *mut RECT, style: u32, menu: i32, ex: u32) -> i32;
    fn SetFocus(h: HWND) -> HWND;
    fn GetFocus() -> HWND;
    fn GetParent(h: HWND) -> HWND;
    fn GetKeyState(vk: i32) -> i16;
    fn InvalidateRect(h: HWND, r: *const RECT, erase: i32) -> i32;
    fn BeginPaint(h: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(h: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn GetClientRect(h: HWND, r: *mut RECT) -> i32;
    fn GetCursorPos(p: *mut POINT) -> i32;
    fn ScreenToClient(h: HWND, p: *mut POINT) -> i32;
    fn SetCursor(c: HCURSOR) -> HCURSOR;
    fn SetWindowLongPtrW(h: HWND, idx: isize, val: isize) -> isize;
    fn CallWindowProcW(p: isize, h: HWND, msg: u32, wp: usize, lp: isize) -> isize;
    fn SetWindowCompositionAttribute(h: HWND, data: *mut WINDOWCOMPOSITIONATTRIBDATA) -> i32;
}

#[repr(C)]
struct ACCENT_POLICY {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WINDOWCOMPOSITIONATTRIBDATA {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

#[link(name = "gdi32")]
extern "system" {
    #[allow(clippy::too_many_arguments)]
    fn CreateFontW(
        h: i32,
        w: i32,
        esc: i32,
        ori: i32,
        weight: i32,
        italic: u32,
        under: u32,
        strike: u32,
        charset: u32,
        out_prec: u32,
        clip_prec: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> HFONT;
    fn DeleteObject(o: HGDIOBJ) -> i32;
    fn SelectObject(hdc: HDC, o: HGDIOBJ) -> HGDIOBJ;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetBkColor(hdc: HDC, c: u32) -> u32;
    fn SetTextColor(hdc: HDC, c: u32) -> u32;
    fn CreateSolidBrush(c: u32) -> HBRUSH;
    fn DrawTextW(hdc: HDC, s: *const u16, n: i32, r: *mut RECT, flags: u32) -> i32;
    fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn SaveDC(hdc: HDC) -> i32;
    fn RestoreDC(hdc: HDC, saved: i32) -> i32;
    fn IntersectClipRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> i32;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> *mut c_void;
    fn BitBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> i32;
    fn DeleteDC(hdc: HDC) -> i32;
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const GDIPLUS_STARTUP_INPUT, output: *mut c_void) -> i32;
    fn GdipCreateFromHDC(hdc: HDC, g: *mut *mut c_void) -> i32;
    fn GdipDeleteGraphics(g: *mut c_void) -> i32;
    fn GdipFlush(g: *mut c_void, intent: i32) -> i32;
    fn GdipSetSmoothingMode(g: *mut c_void, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(g: *mut c_void, mode: i32) -> i32;
    fn GdipCreatePath(fill_mode: i32, path: *mut *mut c_void) -> i32;
    fn GdipAddPathArc(path: *mut c_void, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    fn GdipAddPathRectangle(path: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipClosePathFigure(path: *mut c_void) -> i32;
    fn GdipDeletePath(path: *mut c_void) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    fn GdipFillPath(g: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    fn GdipDeletePen(pen: *mut c_void) -> i32;
    fn GdipDrawPath(g: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    fn GdipFillRectangle(g: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipFillEllipse(g: *mut c_void, brush: *mut c_void, x: f32, y: f32, w: f32, h: f32) -> i32;
}

#[repr(C)]
struct GDIPLUS_STARTUP_INPUT {
    version: u32,
    callback: *mut c_void,
    suppress_bg: i32,
    suppress_codecs: i32,
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(h: HWND, attr: u32, pv: *const c_void, size: u32) -> i32;
}

#[link(name = "uxtheme")]
extern "system" {
    fn SetWindowTheme(h: HWND, app: *const u16, idlist: *const u16) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(h: HWND, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn AttachConsole(pid: u32) -> i32;
}

// ---------------------------------------------------------------- utils

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn argb(a: u32, r: u32, g: u32, b: u32) -> u32 {
    ((a & 0xFF) << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)
}

/// ARGB -> COLORREF (GDI usa 0x00BBGGRR)
fn cref(c: u32) -> u32 {
    let r = (c >> 16) & 0xFF;
    let g = (c >> 8) & 0xFF;
    let b = c & 0xFF;
    r | (g << 8) | (b << 16)
}

// paleta
const C_CARD: u32 = 0xFF16181F;
const C_CARD_BORDER: u32 = 0xFF272A34;
const C_INSET: u32 = 0xFF1E2027;
const C_INSET_BORDER: u32 = 0xFF333642;
const C_TEXT: u32 = 0xFFF2F3F5;
const C_TEXT2: u32 = 0xFFA7AAB4;
const C_TEXT3: u32 = 0xFF7B7E89;
const C_ACCENT: u32 = 0xFFFF2D46;
const C_ACCENT_HOVER: u32 = 0xFFFF475C;
const C_ACCENT_DOWN: u32 = 0xFFD9223A;
const C_GREEN: u32 = 0xFF3DDC84;
const C_AMBER: u32 = 0xFFFFB020;
const C_SOFT_RED: u32 = 0xFFFF6B6B;
const C_DARK_ON_LIGHT: u32 = 0xFF0D0E11;

// ---------------------------------------------------------------- paths

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|x| x.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}
fn bin_dir() -> PathBuf {
    exe_dir().join("bin")
}
fn yt_dlp_exe() -> PathBuf {
    bin_dir().join("yt-dlp.exe")
}
fn dir_writable(p: &PathBuf) -> bool {
    let probe = p.join(".escrita_teste.tmp");
    match fs::write(&probe, b"x") {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}
fn out_dir() -> PathBuf {
    let local = exe_dir().join("saida");
    if fs::create_dir_all(&local).is_ok() && dir_writable(&local) {
        return local;
    }
    let alt = std::env::var_os("LOCALAPPDATA")
        .map(|v| PathBuf::from(v).join("ExtratorAudio").join("saida"))
        .unwrap_or_else(|| local.clone());
    let _ = fs::create_dir_all(&alt);
    alt
}
fn data_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(v).join("ExtratorAudio");
        if fs::create_dir_all(&p).is_ok() && dir_writable(&p) {
            return p;
        }
    }
    let p = exe_dir().join("dados");
    let _ = fs::create_dir_all(&p);
    p
}
fn cookies_path() -> PathBuf {
    data_dir().join("cookies.txt")
}
fn profile_dir() -> PathBuf {
    data_dir().join("perfil-navegador")
}
fn file_has_auth_cookie(path: &PathBuf) -> bool {
    match fs::read_to_string(path) {
        Ok(txt) => txt.lines().any(|l| {
            let l = l.trim();
            if l.starts_with('#') || l.is_empty() {
                return false;
            }
            let mut it = l.split('\t');
            match (it.next(), it.nth(4)) {
                (_, Some(name)) => matches!(
                    name,
                    "LOGIN_INFO" | "__Secure-1PSID" | "__Secure-3PSID" | "SAPISID" | "__Secure-1PSIDTS" | "__Secure-3PSIDTS"
                ),
                _ => false,
            }
        }),
        Err(_) => false,
    }
}
fn cookies_info() -> Option<(usize, bool)> {
    let p = cookies_path();
    let txt = fs::read_to_string(&p).ok()?;
    let count = txt
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#') && l.contains('\t'))
        .count();
    if count == 0 {
        return None;
    }
    Some((count, file_has_auth_cookie(&p)))
}
fn find_browser() -> Option<(PathBuf, String)> {
    let mut cands: Vec<PathBuf> = Vec::new();
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let pf86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);
    let lad = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    if let Some(b) = &pf {
        cands.push(b.join("Google").join("Chrome").join("Application").join("chrome.exe"));
    }
    if let Some(b) = &pf86 {
        cands.push(b.join("Google").join("Chrome").join("Application").join("chrome.exe"));
    }
    if let Some(b) = &lad {
        cands.push(b.join("Google").join("Chrome").join("Application").join("chrome.exe"));
    }
    if let Some(b) = &pf86 {
        cands.push(b.join("Microsoft").join("Edge").join("Application").join("msedge.exe"));
    }
    if let Some(b) = &pf {
        cands.push(b.join("Microsoft").join("Edge").join("Application").join("msedge.exe"));
    }
    for c in cands {
        if c.exists() {
            let name = c.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            return Some((c, name));
        }
    }
    None
}

// ---------------------------------------------------------------- argumentos yt-dlp

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Mp3,
    Mp4,
    M4a,
}
impl Mode {
    fn idx(self) -> usize {
        match self {
            Mode::Mp3 => 0,
            Mode::Mp4 => 1,
            Mode::M4a => 2,
        }
    }
    fn from_idx(i: usize) -> Mode {
        match i {
            1 => Mode::Mp4,
            2 => Mode::M4a,
            _ => Mode::Mp3,
        }
    }
}
const MODE_LABELS: [&str; 3] = ["MP3", "MP4", "M4A"];
const QUAL_LABELS: [&str; 5] = ["Melhor", "1080p", "720p", "480p", "360p"];

fn quality_res(idx: usize) -> Option<u32> {
    match idx {
        1 => Some(1080),
        2 => Some(720),
        3 => Some(480),
        4 => Some(360),
        _ => None,
    }
}

fn build_args(mode: Mode, url: &str, qual_idx: usize, playlist: bool, outdir: &PathBuf) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "--ignore-config".into(),
        "--newline".into(),
        "--no-colors".into(),
        "--no-mtime".into(),
        "--encoding".into(),
        "utf-8".into(),
        "--windows-filenames".into(),
        "--retries".into(),
        "10".into(),
        "--fragment-retries".into(),
        "10".into(),
        "--ffmpeg-location".into(),
        bin_dir().to_string_lossy().to_string(),
        "-o".into(),
        format!("{}\\%(title)s [%(id)s].%(ext)s", outdir.to_string_lossy()),
    ];
    let deno = bin_dir().join("deno.exe");
    if deno.exists() {
        a.push("--js-runtimes".into());
        a.push(format!("deno:{}", deno.to_string_lossy()));
    }
    let cookies = cookies_path();
    if cookies.exists() {
        a.push("--cookies".into());
        a.push(cookies.to_string_lossy().to_string());
    }
    a.push("--extractor-args".into());
    a.push("youtube:player_client=default,android_vr,web_embedded".into());
    a.push(if playlist { "--yes-playlist".into() } else { "--no-playlist".into() });
    match mode {
        Mode::Mp3 => {
            for s in ["-x", "--audio-format", "mp3", "--audio-quality", "0"] {
                a.push(s.into());
            }
        }
        Mode::M4a => {
            for s in ["-f", "ba[ext=m4a]/ba/b", "-x", "--audio-format", "m4a", "--audio-quality", "0"] {
                a.push(s.into());
            }
        }
        Mode::Mp4 => {
            for s in ["-f", "bv*+ba/b", "--merge-output-format", "mp4"] {
                a.push(s.into());
            }
            let sort = match quality_res(qual_idx) {
                Some(h) => format!("res:{},ext:mp4:m4a", h),
                None => "ext:mp4:m4a".to_string(),
            };
            a.push("-S".into());
            a.push(sort);
        }
    }
    a.push("--".into());
    a.push(url.to_string());
    a
}

// ---------------------------------------------------------------- tarefas

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum TaskKind {
    #[default]
    YtDlp,
    Capture,
}

#[derive(Default)]
struct Shared {
    kind: TaskKind,
    lines: Vec<String>,
    done: bool,
    code: Option<i32>,
    last_file: Option<String>,
    capture: Option<Option<(usize, bool)>>,
}

fn push_line(log: &mut Vec<String>, line: &str) {
    let l = line.trim_end().to_string();
    if l.is_empty() {
        return;
    }
    let is_prog = l.starts_with("[download]");
    if is_prog && log.last().map_or(false, |p| p.starts_with("[download]")) {
        if let Some(last) = log.last_mut() {
            *last = l;
        }
    } else {
        log.push(l);
    }
    if log.len() > 1000 {
        log.drain(0..300);
    }
}

fn destination_of(line: &str) -> Option<String> {
    let clean = |s: &str| s.trim().trim_matches('"').to_string();
    if let Some(i) = line.rfind("Destination:") {
        let p = clean(&line[i + "Destination:".len()..]);
        if !p.is_empty() {
            return Some(p);
        }
    }
    if line.starts_with("[Merger]") {
        if let Some(i) = line.find(" into ") {
            let p = clean(&line[i + 6..]);
            if !p.is_empty() {
                return Some(p);
            }
        }
    }
    if line.starts_with("[download]") && line.contains("has already been downloaded") {
        if let Some(i) = line.find("] ") {
            let rest = &line[i + 2..];
            if let Some(j) = rest.find(" has already") {
                let p = clean(&rest[..j]);
                if !p.is_empty() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn pump<R: Read>(r: R, shared: Arc<Mutex<Shared>>) {
    let mut br = BufReader::new(r);
    let mut buf: Vec<u8> = Vec::new();
    loop {
        buf.clear();
        match br.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let line = String::from_utf8_lossy(&buf);
        let line = line.trim_end_matches(['\r', '\n']).to_string();
        if line.is_empty() {
            continue;
        }
        if let Some(p) = destination_of(&line) {
            shared.lock().unwrap().last_file = Some(p);
        }
        let mut g = shared.lock().unwrap();
        push_line(&mut g.lines, &line);
    }
}

fn start_task(kind: TaskKind, exe: PathBuf, args: Vec<String>, post: Option<Box<dyn FnOnce(&mut Shared) + Send>>) {
    let shared = Arc::new(Mutex::new(Shared {
        kind,
        ..Shared::default()
    }));
    APP.with(|a| {
        let mut app = a.borrow_mut();
        app.log.clear();
        app.rendered.clear();
        app.running = true;
        app.shared = Some(shared.clone());
    });
    thread::spawn(move || {
        #[allow(unused_assignments)]
        let mut code: i32 = -1;
        if !exe.exists() {
            shared
                .lock()
                .unwrap()
                .lines
                .push(format!("ERRO: programa nao encontrado em {}", exe.to_string_lossy()));
            code = 2;
        } else {
            let child = Command::new(&exe)
                .args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
            match child {
                Err(e) => {
                    shared
                        .lock()
                        .unwrap()
                        .lines
                        .push(format!("ERRO ao iniciar {}: {}", exe.to_string_lossy(), e));
                    code = 2;
                }
                Ok(mut ch) => {
                    let so = ch.stdout.take();
                    let se = ch.stderr.take();
                    let s1 = shared.clone();
                    let t1 = thread::spawn(move || {
                        if let Some(r) = so {
                            pump(r, s1);
                        }
                    });
                    let s2 = shared.clone();
                    let t2 = thread::spawn(move || {
                        if let Some(r) = se {
                            pump(r, s2);
                        }
                    });
                    let _ = t1.join();
                    let _ = t2.join();
                    code = ch.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
                }
            }
        }
        let mut g = shared.lock().unwrap();
        if let Some(f) = post {
            f(&mut g);
        }
        g.code = Some(code);
        g.done = true;
    });
}

fn start_ytdlp(args: Vec<String>) {
    start_task(TaskKind::YtDlp, yt_dlp_exe(), args, None);
}

// ---------------------------------------------------------------- layout / estado UI

const W: f32 = 680.0;
const H: f32 = 726.0;

#[derive(Clone, Copy, Default, Debug)]
struct Hit {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
impl Hit {
    fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px <= self.x + self.w && py <= self.y + self.h
    }
    fn right(&self) -> f32 {
        self.x + self.w
    }
    fn bottom(&self) -> f32 {
        self.y + self.h
    }
    fn shrink(&self, d: f32) -> Hit {
        Hit {
            x: self.x + d,
            y: self.y + d,
            w: self.w - 2.0 * d,
            h: self.h - 2.0 * d,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Mode(u8),
    Qual(u8),
    Playlist,
    Go,
    Update,
    Open,
    Login,
    Capture,
    Import,
    Logout,
    Help(usize),
    CloseHelp,
}

struct Lay {
    card_video: Hit,
    url_frame: Hit,
    edit_url: Hit,
    seg_fmt: Hit,
    seg_fmt_items: [Hit; 3],
    seg_qual: Hit,
    seg_qual_items: [Hit; 5],
    sw_play: Hit,
    sw_play_hit: Hit,
    btn_go: Hit,
    btn_upd: Hit,
    btn_open: Hit,
    card_acct: Hit,
    btn_login: Hit,
    btn_capture: Hit,
    btn_import: Hit,
    btn_logout: Hit,
    card_log: Hit,
    edit_log: Hit,
    btn_help: Hit,
    q_help: [Hit; 3],
    help_panel: Hit,
    help_close: Hit,
    help_view: Hit,
}

fn layout() -> Lay {
    let m = 28.0f32;
    let cw = W - 2.0 * m;
    let mut seg_fmt_items = [Hit::default(); 3];
    for i in 0..3 {
        seg_fmt_items[i] = Hit {
            x: 46.0 + 88.0 * i as f32,
            y: 200.0,
            w: 88.0,
            h: 36.0,
        };
    }
    let qw = [76.0f32, 54.0, 54.0, 54.0, 54.0];
    let mut seg_qual_items = [Hit::default(); 5];
    let mut x = 334.0f32;
    for i in 0..5 {
        seg_qual_items[i] = Hit {
            x,
            y: 200.0,
            w: qw[i],
            h: 36.0,
        };
        x += qw[i];
    }
    Lay {
        card_video: Hit { x: m, y: 88.0, w: cw, h: 200.0 },
        url_frame: Hit { x: 46.0, y: 124.0, w: 588.0, h: 42.0 },
        edit_url: Hit { x: 58.0, y: 131.0, w: 564.0, h: 28.0 },
        seg_fmt: Hit { x: 46.0, y: 200.0, w: 264.0, h: 36.0 },
        seg_fmt_items,
        seg_qual: Hit { x: 334.0, y: 200.0, w: 292.0, h: 36.0 },
        seg_qual_items,
        sw_play: Hit { x: 46.0, y: 250.0, w: 40.0, h: 22.0 },
        sw_play_hit: Hit { x: 40.0, y: 240.0, w: 320.0, h: 40.0 },
        btn_go: Hit { x: 28.0, y: 300.0, w: 200.0, h: 44.0 },
        btn_upd: Hit { x: 240.0, y: 300.0, w: 170.0, h: 44.0 },
        btn_open: Hit { x: 422.0, y: 300.0, w: 150.0, h: 44.0 },
        card_acct: Hit { x: 28.0, y: 360.0, w: 624.0, h: 122.0 },
        btn_login: Hit { x: 46.0, y: 428.0, w: 156.0, h: 34.0 },
        btn_capture: Hit { x: 212.0, y: 428.0, w: 148.0, h: 34.0 },
        btn_import: Hit { x: 370.0, y: 428.0, w: 170.0, h: 34.0 },
        btn_logout: Hit { x: 560.0, y: 428.0, w: 72.0, h: 34.0 },
        card_log: Hit { x: 28.0, y: 494.0, w: 624.0, h: 190.0 },
        edit_log: Hit { x: 44.0, y: 534.0, w: 592.0, h: 136.0 },
        btn_help: Hit { x: 620.0, y: 22.0, w: 32.0, h: 32.0 },
        q_help: [
            Hit { x: 614.0, y: 100.0, w: 18.0, h: 18.0 },
            Hit { x: 614.0, y: 372.0, w: 18.0, h: 18.0 },
            Hit { x: 614.0, y: 504.0, w: 18.0, h: 18.0 },
        ],
        help_panel: Hit { x: 40.0, y: 40.0, w: 600.0, h: 646.0 },
        help_close: Hit { x: 534.0, y: 634.0, w: 90.0, h: 36.0 },
        help_view: Hit { x: 60.0, y: 122.0, w: 556.0, h: 486.0 },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SK {
    Info,
    Ok,
    Err,
}

struct Fonts {
    title: HFONT,
    body: HFONT,
    body_b: HFONT,
    small: HFONT,
    small_b: HFONT,
    btn: HFONT,
    btn_b: HFONT,
    log: HFONT,
    h_head: HFONT,
    h_body: HFONT,
    entry: HFONT,
}
impl Default for Fonts {
    fn default() -> Self {
        Fonts {
            title: null_mut(),
            body: null_mut(),
            body_b: null_mut(),
            small: null_mut(),
            small_b: null_mut(),
            btn: null_mut(),
            btn_b: null_mut(),
            log: null_mut(),
            h_head: null_mut(),
            h_body: null_mut(),
            entry: null_mut(),
        }
    }
}

struct App {
    log: Vec<String>,
    running: bool,
    shared: Option<Arc<Mutex<Shared>>>,
    mode: Mode,
    quality: usize,
    playlist: bool,
    status: String,
    sk: SK,
    hover: Option<Act>,
    pressed: Option<Act>,
    help: bool,
    help_focus: usize,
    help_scroll: f32,
    help_max: f32,
    acct: Option<(usize, bool)>,
    backdrop_ok: bool,
    fonts: Fonts,
    cursor_hand: HCURSOR,
    brush_url: HBRUSH,
    brush_log: HBRUSH,
    brush_btnface: HBRUSH,
    rendered: String,
}

thread_local! {
    static APP: RefCell<App> = RefCell::new(App {
        log: Vec::new(),
        running: false,
        shared: None,
        mode: Mode::Mp3,
        quality: 1,
        playlist: false,
        status: String::from("Pronto."),
        sk: SK::Info,
        hover: None,
        pressed: None,
        help: false,
        help_focus: 0,
        help_scroll: 0.0,
        help_max: 0.0,
        acct: None,
        backdrop_ok: false,
        fonts: Fonts::default(),
        cursor_hand: null_mut(),
        brush_url: null_mut(),
        brush_log: null_mut(),
        brush_btnface: null_mut(),
        rendered: String::new(),
    });
    static PREV_EDIT_PROC: RefCell<isize> = RefCell::new(0);
    static BRUSHES: RefCell<[HBRUSH; 3]> = RefCell::new([null_mut(), null_mut(), null_mut()]);
    static BUFFER: RefCell<(HDC, *mut c_void)> = RefCell::new((null_mut(), null_mut()));
}

fn set_status(app: &mut App, s: &str, sk: SK) {
    app.status = s.to_string();
    app.sk = sk;
}

// ---------------------------------------------------------------- ajuda

const HELP: &[(&str, &str)] = &[
    (
        "1. Link do vídeo",
        "Cole o endereço do vídeo: youtube.com/watch?v=..., youtu.be/..., Shorts ou transmissão ao vivo. Um vídeo por vez, a não ser que “Baixar playlist completa” esteja ligada. Enter no campo já inicia a extração. Links de outros sites suportados pelo yt-dlp também funcionam.",
    ),
    (
        "2. Formato",
        "MP3: extrai só o áudio e converte para MP3 de alta qualidade (arquivo .mp3). MP4: baixa vídeo + áudio e entrega um .mp4 (H.264/AAC) compatível com qualquer aparelho. M4A: mantém o áudio original do YouTube em .m4a (AAC) sem recomprimir — mais rápido e fiel ao original.",
    ),
    (
        "3. Qualidade (MP4)",
        "Limite máximo de resolução do vídeo MP4. “Melhor” pega a maior disponível; 1080p/720p/480p/360p limitam a altura. Só se aplica ao formato MP4; fica desativado nos outros formatos.",
    ),
    (
        "4. Baixar playlist completa",
        "Desligado (padrão): baixa apenas o vídeo do link. Ligado: se o link for de uma playlist ou canal, baixa todos os itens em sequência, com o mesmo formato e a mesma pasta.",
    ),
    (
        "5. Extrair",
        "Inicia o download e a conversão. O passo a passo aparece em Atividade e a barra inferior mostra o resultado. O arquivo final fica na pasta “saida” ao lado do programa — use “Abrir pasta” para vê-la.",
    ),
    (
        "6. Atualizar yt-dlp",
        "O YouTube muda com frequência e o yt-dlp é atualizado quase toda semana. Se aparecer erro de extração ou “formato não disponível”, clique aqui para baixar a versão nova (precisa de internet).",
    ),
    (
        "7. Abrir pasta",
        "Abre no Explorer a pasta onde os arquivos são salvos: a pasta “saida” ao lado do programa ou, se ela não permitir escrita, %LOCALAPPDATA%\\ExtratorAudio\\saida.",
    ),
    (
        "8. Conta Google (opcional)",
        "Conectado, o download usa a sua sessão do YouTube: vídeos privados seus, restritos por idade, de membros e a verificação anti-bot (“Sign in to confirm you're not a bot”). Como conectar: 1) “Entrar com Google” abre o Chrome/Edge com um perfil só do programa — a senha é digitada no navegador, direto no Google; 2) faça login na janela; 3) “Capturar sessão” guarda os cookies e passa a usá-los. “Importar cookies.txt” aceita um arquivo Netscape exportado (útil para Firefox). “Sair” apaga cookies e perfil. Os cookies dão acesso à sua conta: não compartilhe e clique em “Sair” se emprestar o PC.",
    ),
    (
        "9. Atividade",
        "Mostra em tempo real o que o yt-dlp está fazendo: busca de formatos, download, conversão. Na última linha aparece o arquivo salvo ou a mensagem de erro.",
    ),
    (
        "10. Dicas e limites",
        "• Vídeos privados ou restritos exigem login. • Em redes marcadas pelo YouTube (VPN/datacenter) o programa tenta clientes alternativos e pode cair para 240–360p. • MP4 prioriza H.264 para compatibilidade. • Cookies expiram: clique em “Sair”, conecte de novo e capture. • Use apenas para conteúdo que você tem direito de baixar.",
    ),
];

// ---------------------------------------------------------------- desenho (GDI+ formas)

unsafe fn g_fill_round(g: *mut c_void, r: Hit, rad: f32, color: u32) {
    let mut p: *mut c_void = null_mut();
    GdipCreatePath(GDIP_FILLMODE_WINDING, &mut p);
    if rad <= 0.0 {
        GdipAddPathRectangle(p, r.x, r.y, r.w, r.h);
    } else {
        let d = rad * 2.0;
        GdipAddPathArc(p, r.x, r.y, d, d, 180.0, 90.0);
        GdipAddPathArc(p, r.right() - d, r.y, d, d, 270.0, 90.0);
        GdipAddPathArc(p, r.right() - d, r.bottom() - d, d, d, 0.0, 90.0);
        GdipAddPathArc(p, r.x, r.bottom() - d, d, d, 90.0, 90.0);
    }
    GdipClosePathFigure(p);
    let mut b: *mut c_void = null_mut();
    GdipCreateSolidFill(color, &mut b);
    GdipFillPath(g, b, p);
    GdipDeleteBrush(b);
    GdipDeletePath(p);
}

unsafe fn g_stroke_round(g: *mut c_void, r: Hit, rad: f32, color: u32, width: f32) {
    let mut p: *mut c_void = null_mut();
    GdipCreatePath(GDIP_FILLMODE_WINDING, &mut p);
    if rad <= 0.0 {
        GdipAddPathRectangle(p, r.x, r.y, r.w, r.h);
    } else {
        let d = rad * 2.0;
        GdipAddPathArc(p, r.x, r.y, d, d, 180.0, 90.0);
        GdipAddPathArc(p, r.right() - d, r.y, d, d, 270.0, 90.0);
        GdipAddPathArc(p, r.right() - d, r.bottom() - d, d, d, 0.0, 90.0);
        GdipAddPathArc(p, r.x, r.bottom() - d, d, d, 90.0, 90.0);
    }
    GdipClosePathFigure(p);
    let mut pen: *mut c_void = null_mut();
    GdipCreatePen1(color, width, GDIP_UNIT_PIXEL, &mut pen);
    GdipDrawPath(g, pen, p);
    GdipDeletePen(pen);
    GdipDeletePath(p);
}

fn blend_argb(c1: u32, c2: u32, t: f32) -> u32 {
    let ch = |shift: u32| -> u32 {
        let a = ((c1 >> shift) & 0xFF) as f32;
        let b = ((c2 >> shift) & 0xFF) as f32;
        (a + (b - a) * t).round().clamp(0.0, 255.0) as u32
    };
    (0xFF << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

unsafe fn g_vgradient(g: *mut c_void, r: Hit, top: u32, bot: u32) {
    let steps = 72;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let col = blend_argb(top, bot, t);
        let y0 = r.y + r.h * i as f32 / steps as f32;
        g_fill_rect(
            g,
            Hit {
                x: r.x,
                y: y0,
                w: r.w,
                h: r.h / steps as f32 + 0.6,
            },
            col,
        );
    }
}

unsafe fn g_fill_rect(g: *mut c_void, r: Hit, color: u32) {
    let mut b: *mut c_void = null_mut();
    GdipCreateSolidFill(color, &mut b);
    GdipFillRectangle(g, b, r.x, r.y, r.w, r.h);
    GdipDeleteBrush(b);
}

unsafe fn g_fill_circle(g: *mut c_void, cx: f32, cy: f32, rad: f32, color: u32) {
    let mut b: *mut c_void = null_mut();
    GdipCreateSolidFill(color, &mut b);
    GdipFillEllipse(g, b, cx - rad, cy - rad, rad * 2.0, rad * 2.0);
    GdipDeleteBrush(b);
}

#[derive(Clone, Copy, PartialEq)]
enum BS {
    Accent,
    White,
    Ghost,
    GhostSubtle,
}

unsafe fn g_button(g: *mut c_void, r: Hit, style: BS, enabled: bool, hovered: bool, pressed: bool) {
    let rad = 11.0;
    match style {
        BS::Accent => {
            let c = if !enabled {
                0xFF3A242A
            } else if pressed {
                C_ACCENT_DOWN
            } else if hovered {
                C_ACCENT_HOVER
            } else {
                C_ACCENT
            };
            g_fill_round(g, r, rad, c);
        }
        BS::White => {
            let c = if !enabled {
                0xFF3A3C44
            } else if pressed {
                0xFFD9DBDF
            } else if hovered {
                0xFFFFFFFF
            } else {
                0xFFF1F2F4
            };
            g_fill_round(g, r, rad, c);
        }
        BS::Ghost | BS::GhostSubtle => {
            if enabled && pressed {
                g_fill_round(g, r, rad, 0xFF13141A);
            } else if enabled && hovered {
                g_fill_round(g, r, rad, 0xFF1E2028);
            }
            let border = if !enabled { 0xFF22242B } else if style == BS::GhostSubtle { 0xFF262832 } else { C_INSET_BORDER };
            g_stroke_round(g, r, rad, border, 1.0);
        }
    }
}

// ---------------------------------------------------------------- texto (GDI)

unsafe fn txt(hdc: HDC, s: &str, r: Hit, font: HFONT, color: u32, flags: u32) -> i32 {
    let mut rc = RECT {
        left: r.x.round() as i32,
        top: r.y.round() as i32,
        right: r.right().round() as i32,
        bottom: r.bottom().round() as i32,
    };
    SelectObject(hdc, font as HGDIOBJ);
    SetTextColor(hdc, cref(color));
    SetBkMode(hdc, 1);
    let ws = wide(s);
    DrawTextW(hdc, ws.as_ptr(), -1, &mut rc, flags | DT_NOPREFIX)
}

unsafe fn measure_h(hdc: HDC, s: &str, w: f32, font: HFONT) -> i32 {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: w.round() as i32,
        bottom: 0,
    };
    SelectObject(hdc, font as HGDIOBJ);
    SetBkMode(hdc, 1);
    let ws = wide(s);
    DrawTextW(hdc, ws.as_ptr(), -1, &mut rc, DT_WORDBREAK | DT_CALCRECT | DT_NOPREFIX);
    rc.bottom - rc.top
}

// ---------------------------------------------------------------- zonas clicaveis

fn zones(app: &App, lay: &Lay) -> Vec<(Hit, Act)> {
    if app.help {
        return vec![(lay.help_close, Act::CloseHelp)];
    }
    let mut v: Vec<(Hit, Act)> = vec![
        (lay.seg_fmt_items[0], Act::Mode(0)),
        (lay.seg_fmt_items[1], Act::Mode(1)),
        (lay.seg_fmt_items[2], Act::Mode(2)),
        (lay.sw_play_hit, Act::Playlist),
        (lay.btn_go, Act::Go),
        (lay.btn_upd, Act::Update),
        (lay.btn_open, Act::Open),
        (lay.btn_login, Act::Login),
        (lay.btn_capture, Act::Capture),
        (lay.btn_import, Act::Import),
        (lay.btn_logout, Act::Logout),
        (lay.btn_help, Act::Help(0)),
        (lay.q_help[0], Act::Help(0)),
        (lay.q_help[1], Act::Help(1)),
        (lay.q_help[2], Act::Help(2)),
    ];
    if app.mode == Mode::Mp4 {
        for i in 0..5 {
            v.push((lay.seg_qual_items[i], Act::Qual(i as u8)));
        }
    }
    v
}

fn act_enabled(app: &App, act: Act) -> bool {
    if app.help {
        return act == Act::CloseHelp;
    }
    if app.running {
        return matches!(act, Act::Playlist | Act::Open | Act::Help(_) | Act::Qual(_) | Act::Mode(_));
    }
    true
}

fn act_at(app: &App, lay: &Lay, px: f32, py: f32) -> Option<Act> {
    for (r, a) in zones(app, lay) {
        if r.contains(px, py) && act_enabled(app, a) {
            return Some(a);
        }
    }
    None
}

// ---------------------------------------------------------------- acoes

unsafe fn get_text(hwnd: HWND, id: i32) -> String {
    let h = GetDlgItem(hwnd, id);
    let len = GetWindowTextLengthW(h);
    let mut buf = vec![0u16; (len + 2) as usize];
    let n = GetWindowTextW(h, buf.as_mut_ptr(), len + 2);
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

unsafe fn msgbox(hwnd: HWND, text: &str, ty: u32) {
    MessageBoxW(hwnd, wide(text).as_ptr(), wide("Extrator de Audio").as_ptr(), ty);
}

unsafe fn invalidate(hwnd: HWND) {
    InvalidateRect(hwnd, null(), 0);
}

unsafe fn open_help(hwnd: HWND, focus_key: usize) {
    let idx = match focus_key {
        1 => 7,
        2 => 8,
        _ => 0,
    };
    APP.with(|c| {
        let mut app = c.borrow_mut();
        app.help = true;
        app.help_focus = idx.min(HELP.len() - 1);
        app.help_scroll = -1.0; // sentinela: rolar ate a secao focada no proximo paint
        app.hover = None;
        app.pressed = None;
    });
    let lay = layout();
    ShowWindow(GetDlgItem(hwnd, ID_URL), 0);
    ShowWindow(GetDlgItem(hwnd, ID_LOG), 0);
    SetFocus(hwnd);
    let _ = lay;
    invalidate(hwnd);
}

unsafe fn close_help(hwnd: HWND) {
    APP.with(|c| {
        let mut app = c.borrow_mut();
        app.help = false;
        app.hover = None;
        app.pressed = None;
    });
    ShowWindow(GetDlgItem(hwnd, ID_URL), 5);
    ShowWindow(GetDlgItem(hwnd, ID_LOG), 5);
    SetFocus(GetDlgItem(hwnd, ID_URL));
    invalidate(hwnd);
}

unsafe fn do_extract(hwnd: HWND) {
    let url = get_text(hwnd, ID_URL).trim().to_string();
    if url.is_empty() {
        msgbox(hwnd, "Cole o link do video no campo \"Link do video\".", 0x40);
        return;
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        msgbox(hwnd, "O link deve comecar com http:// ou https://", 0x30);
        return;
    }
    if url.contains(' ') || url.contains('\n') || url.contains('\r') {
        msgbox(hwnd, "O link contem espacos ou quebras de linha.", 0x30);
        return;
    }
    if !yt_dlp_exe().exists() {
        msgbox(
            hwnd,
            &format!(
                "yt-dlp.exe nao encontrado em:\n{}\n\nMantenha a pasta \"bin\" junto do executavel.",
                bin_dir().to_string_lossy()
            ),
            0x10,
        );
        return;
    }
    let (mode, qual, playlist) = APP.with(|c| {
        let app = c.borrow();
        (app.mode, app.quality, app.playlist)
    });
    let out = out_dir();
    if fs::create_dir_all(&out).is_err() {
        msgbox(
            hwnd,
            &format!("Nao foi possivel criar a pasta de saida:\n{}", out.to_string_lossy()),
            0x10,
        );
        return;
    }
    let args = build_args(mode, &url, qual, playlist, &out);
    start_ytdlp(args);
    APP.with(|c| {
        let mut app = c.borrow_mut();
        set_status(&mut app, "Iniciando...", SK::Info);
        app.acct = cookies_info();
    });
    SetTimer(hwnd, TIMER_TASK, 150, None);
    invalidate(hwnd);
}

unsafe fn do_update(hwnd: HWND) {
    if !yt_dlp_exe().exists() {
        msgbox(hwnd, "yt-dlp.exe nao encontrado na pasta bin.", 0x10);
        return;
    }
    let args: Vec<String> = vec!["-U".into(), "--no-colors".into(), "--encoding".into(), "utf-8".into()];
    start_ytdlp(args);
    APP.with(|c| set_status(&mut c.borrow_mut(), "Atualizando yt-dlp...", SK::Info));
    SetTimer(hwnd, TIMER_TASK, 150, None);
    invalidate(hwnd);
}

unsafe fn do_login(hwnd: HWND) {
    let (browser, name) = match find_browser() {
        Some(b) => b,
        None => {
            msgbox(
                hwnd,
                "Nenhum Google Chrome ou Microsoft Edge encontrado.\n\nInstale um deles ou use \"Importar cookies.txt...\" com um arquivo exportado no formato Netscape.",
                0x30,
            );
            return;
        }
    };
    let prof = profile_dir();
    let _ = fs::create_dir_all(&prof);
    let args = vec![
        format!("--user-data-dir={}", prof.to_string_lossy()),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
        "--remote-debugging-port=0".to_string(),
        "--remote-allow-origins=*".to_string(),
        "--new-window".to_string(),
        "https://www.youtube.com/".to_string(),
    ];
    match Command::new(&browser).args(&args).spawn() {
        Ok(_) => APP.with(|c| {
            set_status(
                &mut c.borrow_mut(),
                "Navegador aberto: faca login na janela e depois clique em \"Capturar sessao\".",
                SK::Info,
            );
        }),
        Err(e) => msgbox(hwnd, &format!("Falha ao abrir {}: {}", name, e), 0x10),
    }
    invalidate(hwnd);
}

unsafe fn do_capture(hwnd: HWND) {
    let portfile = profile_dir().join("DevToolsActivePort");
    let port = match fs::read_to_string(&portfile) {
        Ok(t) => t.lines().next().unwrap_or("").trim().to_string(),
        Err(_) => {
            msgbox(
                hwnd,
                "O navegador de login nao esta aberto.\n\n1) Clique em \"Entrar com Google\".\n2) Faca login na janela que abrir.\n3) Volte e clique em \"Capturar sessao\".",
                0x40,
            );
            return;
        }
    };
    if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
        msgbox(
            hwnd,
            "Nao foi possivel ler a porta do navegador. Feche a janela aberta pelo programa e clique em \"Entrar com Google\" novamente.",
            0x30,
        );
        return;
    }
    let deno = bin_dir().join("deno.exe");
    let script = bin_dir().join("cookies.ts");
    if !deno.exists() || !script.exists() {
        msgbox(
            hwnd,
            &format!(
                "Arquivos necessarios nao encontrados em {}:\ndeno.exe e cookies.ts",
                bin_dir().to_string_lossy()
            ),
            0x10,
        );
        return;
    }
    let tmp = data_dir().join("cookies.tmp");
    let _ = fs::remove_file(&tmp);
    let cookie_out = cookies_path();
    let tmp2 = tmp.clone();
    let args = vec![
        "run".to_string(),
        "--no-config".to_string(),
        "--quiet".to_string(),
        format!("--allow-net=127.0.0.1:{}", port),
        format!("--allow-write={}", tmp.to_string_lossy()),
        script.to_string_lossy().to_string(),
        port.clone(),
        tmp.to_string_lossy().to_string(),
        "--resumo".to_string(),
    ];
    let post = Box::new(move |g: &mut Shared| {
        if tmp2.exists() {
            let _ = fs::remove_file(&cookie_out);
            if fs::rename(&tmp2, &cookie_out).is_ok() {
                g.capture = Some(cookies_info());
                return;
            }
        }
        let _ = fs::remove_file(&tmp2);
        g.capture = Some(None);
    });
    start_task(TaskKind::Capture, deno, args, Some(post));
    APP.with(|c| set_status(&mut c.borrow_mut(), "Capturando sessao do navegador...", SK::Info));
    SetTimer(hwnd, TIMER_TASK, 150, None);
    invalidate(hwnd);
}

unsafe fn do_import(hwnd: HWND) {
    let mut buf = vec![0u16; 1024];
    let filter: Vec<u16> = "Arquivos cookies.txt\0*.txt\0Todos os arquivos\0*.*\0\0".encode_utf16().collect();
    let title = wide("Escolha o cookies.txt (formato Netscape)");
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.l_struct_size = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwnd_owner = hwnd;
    ofn.h_instance = GetModuleHandleW(null());
    ofn.lpstr_filter = filter.as_ptr();
    ofn.n_filter_index = 1;
    ofn.lpstr_file = buf.as_mut_ptr();
    ofn.n_max_file = buf.len() as u32;
    ofn.lpstr_title = title.as_ptr();
    ofn.flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY;
    if GetOpenFileNameW(&mut ofn) == 0 {
        return;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(0);
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..end]));
    let txt = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            msgbox(hwnd, &format!("Nao foi possivel ler o arquivo:\n{}", e), 0x10);
            return;
        }
    };
    if txt.len() > 4_000_000 {
        msgbox(hwnd, "Arquivo grande demais para ser um cookies.txt.", 0x30);
        return;
    }
    let valid = txt
        .lines()
        .any(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#') && l.matches('\t').count() >= 6);
    if !valid {
        msgbox(
            hwnd,
            "O arquivo nao parece um cookies.txt no formato Netscape (7 campos separados por TAB).",
            0x30,
        );
        return;
    }
    let dest = cookies_path();
    if let Err(e) = fs::write(&dest, txt) {
        msgbox(hwnd, &format!("Falha ao gravar {}: {}", dest.to_string_lossy(), e), 0x10);
        return;
    }
    APP.with(|c| {
        let mut app = c.borrow_mut();
        app.acct = cookies_info();
        set_status(&mut app, "cookies.txt importado.", SK::Ok);
    });
    invalidate(hwnd);
}

unsafe fn do_logout(hwnd: HWND) {
    let _ = fs::remove_file(cookies_path());
    let removed = fs::remove_dir_all(profile_dir()).is_ok();
    APP.with(|c| {
        let mut app = c.borrow_mut();
        app.acct = cookies_info();
        set_status(
            &mut app,
            if removed {
                "Conta desconectada. Cookies e perfil do navegador removidos."
            } else {
                "Conta desconectada. Feche a janela de login para apagar o perfil."
            },
            SK::Info,
        );
    });
    invalidate(hwnd);
}

unsafe fn do_act(hwnd: HWND, act: Act) {
    let lay = layout();
    let _ = lay;
    match act {
        Act::Mode(i) => {
            APP.with(|c| {
                let mut app = c.borrow_mut();
                app.mode = Mode::from_idx(i as usize);
                if app.mode != Mode::Mp4 && app.quality > 4 {
                    app.quality = 1;
                }
            });
            invalidate(hwnd);
        }
        Act::Qual(i) => {
            APP.with(|c| {
                let mut app = c.borrow_mut();
                if app.mode == Mode::Mp4 {
                    app.quality = (i as usize).min(4);
                }
            });
            invalidate(hwnd);
        }
        Act::Playlist => {
            APP.with(|c| {
                let mut app = c.borrow_mut();
                app.playlist = !app.playlist;
            });
            invalidate(hwnd);
        }
        Act::Go => do_extract(hwnd),
        Act::Update => do_update(hwnd),
        Act::Open => {
            let out = out_dir();
            let _ = fs::create_dir_all(&out);
            let op = wide("open");
            let path = wide(&out.to_string_lossy());
            ShellExecuteW(hwnd, op.as_ptr(), path.as_ptr(), null(), null(), 1);
        }
        Act::Login => do_login(hwnd),
        Act::Capture => do_capture(hwnd),
        Act::Import => do_import(hwnd),
        Act::Logout => do_logout(hwnd),
        Act::Help(k) => open_help(hwnd, k),
        Act::CloseHelp => close_help(hwnd),
    }
}

unsafe fn on_timer_task(hwnd: HWND) {
    let arc_opt = APP.with(|a| a.borrow().shared.clone());
    let arc = match arc_opt {
        Some(x) => x,
        None => return,
    };
    let (new_lines, done, code, last_file, kind, capture) = {
        let mut g = arc.lock().unwrap();
        (
            std::mem::take(&mut g.lines),
            g.done,
            g.code,
            g.last_file.clone(),
            g.kind,
            g.capture.take(),
        )
    };
    let redraw = !new_lines.is_empty() || done;
    let mut log_snapshot: Option<Vec<String>> = None;
    APP.with(|a| {
        let mut app = a.borrow_mut();
        let had_new = !new_lines.is_empty();
        for l in &new_lines {
            push_line(&mut app.log, l);
        }
        if had_new {
            if let Some(last) = app.log.last() {
                let s: String = last.chars().take(96).collect();
                app.status = s;
                app.sk = SK::Info;
            }
        }
        if done {
            app.running = false;
            app.shared = None;
            KillTimer(hwnd, TIMER_TASK);
            match kind {
                TaskKind::Capture => {
                    app.acct = cookies_info();
                    let cap = capture.flatten();
                    let ok = cap.is_some();
                    match cap {
                        Some((n, true)) => {
                            push_line(&mut app.log, "== Sessao capturada (login Google ativo) ==");
                            set_status(&mut app, &format!("Sessao capturada: login ativo ({} cookies).", n), SK::Ok);
                        }
                        Some((n, false)) => {
                            push_line(&mut app.log, "== Sessao capturada (anonima, sem login) ==");
                            set_status(
                                &mut app,
                                &format!("Sessao capturada SEM login ({} cookies). Faca login e capture de novo.", n),
                                SK::Err,
                            );
                        }
                        None => {
                            push_line(&mut app.log, "== Falha ao capturar a sessao - veja acima ==");
                            set_status(&mut app, "Falha ao capturar a sessao - veja a Atividade.", SK::Err);
                        }
                    }
                    MessageBeep(if ok { 0x40 } else { 0x10 });
                }
                TaskKind::YtDlp => {
                    let ok = code == Some(0);
                    if ok {
                        if let Some(p) = &last_file {
                            push_line(&mut app.log, &format!("== Concluido: {}", p));
                            let msg = format!("Concluido: {}", file_name(p));
                            set_status(&mut app, &msg, SK::Ok);
                        } else {
                            push_line(&mut app.log, "== Concluido ==");
                            set_status(&mut app, "Concluido com sucesso.", SK::Ok);
                        }
                    } else {
                        push_line(
                            &mut app.log,
                            &format!("== Falhou (codigo {}) - veja a Atividade ==", code.unwrap_or(-1)),
                        );
                        set_status(&mut app, "Falhou - veja a Atividade acima.", SK::Err);
                    }
                    MessageBeep(if ok { 0x40 } else { 0x10 });
                    app.acct = cookies_info();
                }
            }
            log_snapshot = Some(app.log.clone());
        }
    });
    if let Some(lines) = log_snapshot {
        APP.with(|c| {
            let mut app = c.borrow_mut();
            render_log(hwnd, &lines, &mut app);
        });
    }
    if redraw {
        invalidate(hwnd);
    }
}

fn file_name(p: &str) -> String {
    p.rsplit(['\\', '/']).next().unwrap_or(p).to_string()
}

unsafe fn render_log(hwnd: HWND, lines: &[String], app: &mut App) {
    let tail: Vec<&String> = lines.iter().rev().take(400).rev().collect();
    let mut new_text = String::new();
    for (i, l) in tail.iter().enumerate() {
        if i > 0 {
            new_text.push(13 as char);
            new_text.push(10 as char);
        }
        new_text.push_str(l);
    }
    if new_text == app.rendered {
        return;
    }
    let edit = GetDlgItem(hwnd, ID_LOG);
    let old = app.rendered.clone();
    let old_u16 = old.encode_utf16().count();
    let cur_len = GetWindowTextLengthW(edit).max(0) as usize;
    if cur_len != old_u16 {
        // dessincronizado: reescreve tudo
        let w = wide(&new_text);
        SetWindowTextW(edit, w.as_ptr());
    } else {
        // prefixo comum em caracteres
        let mut common_bytes = 0usize;
        let mut common_u16 = 0usize;
        for (a, b) in old.chars().zip(new_text.chars()) {
            if a != b {
                break;
            }
            common_bytes += a.len_utf8();
            common_u16 += a.len_utf16();
        }
        let suffix = &new_text[common_bytes..];
        SendMessageW(edit, 0x00CF /* EM_SETREADONLY */, 0, 0);
        SendMessageW(edit, EM_SETSEL, common_u16, cur_len as isize);
        let w = wide(suffix);
        SendMessageW(edit, 0x00C2 /* EM_REPLACESEL */, 1, w.as_ptr() as isize);
        SendMessageW(edit, 0x00CF /* EM_SETREADONLY */, 1, 0);
    }
    let len = SendMessageW(edit, 0x000E, 0, 0);
    SendMessageW(edit, EM_SETSEL, len as usize, len);
    SendMessageW(edit, EM_SCROLLCARET, 0, 0);
    app.rendered = new_text;
}

// ---------------------------------------------------------------- pintura

unsafe fn paint_impl(hwnd: HWND, hdc: HDC, app: &mut App) {
    let lay = layout();
    let hover = app.hover;
    let press = app.pressed;
    let running = app.running;
    let mut g: *mut c_void = null_mut();
    GdipCreateFromHDC(hdc, &mut g);
    GdipSetSmoothingMode(g, GDIP_SMOOTHING_ANTIALIAS);
    GdipSetPixelOffsetMode(g, GDIP_PIXELOFFSET_HALF);

    // fundo preto profundo com gradiente vertical sutil (estetica "preto acrilico")
    g_vgradient(g, Hit { x: 0.0, y: 0.0, w: W, h: H }, 0xFF12151B, 0xFF08090B);

    // ---- formas de base
    if !app.help {
        // header help button
        g_fill_round(
            g,
            lay.btn_help,
            16.0,
            if hover == Some(Act::Help(0)) { 0xFF24262F } else { 0xFF1A1C22 },
        );
        g_stroke_round(g, lay.btn_help, 16.0, C_CARD_BORDER, 1.0);
        // card video
        g_fill_round(g, lay.card_video, 16.0, C_CARD);
        g_stroke_round(g, lay.card_video, 16.0, C_CARD_BORDER, 1.0);
        let url_focus = GetFocus() == GetDlgItem(hwnd, ID_URL);
        g_fill_round(g, lay.url_frame, 10.0, C_INSET);
        g_stroke_round(
            g,
            lay.url_frame,
            10.0,
            if url_focus { C_ACCENT } else { C_INSET_BORDER },
            if url_focus { 1.5 } else { 1.0 },
        );
        // segmented formato
        g_fill_round(g, lay.seg_fmt, 10.0, 0xFF1B1C23);
        for i in 0..3 {
            let it = lay.seg_fmt_items[i].shrink(3.0);
            if app.mode.idx() == i {
                g_fill_round(g, it, 7.5, 0xFFF1F2F4);
            } else if hover == Some(Act::Mode(i as u8)) {
                g_fill_round(g, it, 7.5, 0xFF252730);
            }
        }
        // segmented qualidade
        let q_enabled = app.mode == Mode::Mp4;
        g_fill_round(g, lay.seg_qual, 10.0, if q_enabled { 0xFF1B1C23 } else { 0xFF17181D });
        if q_enabled {
            for i in 0..5 {
                let it = lay.seg_qual_items[i].shrink(3.0);
                if app.quality == i {
                    g_fill_round(g, it, 7.5, 0xFFF1F2F4);
                } else if hover == Some(Act::Qual(i as u8)) {
                    g_fill_round(g, it, 7.5, 0xFF252730);
                }
            }
        }
        // toggle playlist
        let sw = lay.sw_play;
        g_fill_round(g, sw, sw.h / 2.0, if app.playlist { C_ACCENT } else { 0xFF2B2D36 });
        let kr = sw.h / 2.0 - 3.0;
        let kx = if app.playlist { sw.right() - sw.h / 2.0 } else { sw.x + sw.h / 2.0 };
        g_fill_circle(g, kx, sw.y + sw.h / 2.0, kr, 0xFFF1F2F4);

        // botoes CTA
        let go_en = !running;
        g_button(g, lay.btn_go, BS::Accent, go_en, hover == Some(Act::Go), press == Some(Act::Go));
        g_button(g, lay.btn_upd, BS::Ghost, go_en, hover == Some(Act::Update), press == Some(Act::Update));
        g_button(g, lay.btn_open, BS::Ghost, true, hover == Some(Act::Open), press == Some(Act::Open));

        // card conta
        g_fill_round(g, lay.card_acct, 16.0, C_CARD);
        g_stroke_round(g, lay.card_acct, 16.0, C_CARD_BORDER, 1.0);
        g_button(g, lay.btn_login, BS::White, !running, hover == Some(Act::Login), press == Some(Act::Login));
        g_button(g, lay.btn_capture, BS::Ghost, !running, hover == Some(Act::Capture), press == Some(Act::Capture));
        g_button(g, lay.btn_import, BS::Ghost, !running, hover == Some(Act::Import), press == Some(Act::Import));
        g_button(
            g,
            lay.btn_logout,
            BS::GhostSubtle,
            !running,
            hover == Some(Act::Logout),
            press == Some(Act::Logout),
        );
        // dot status conta
        let dot_color = match app.acct {
            None => 0xFF6B6E78,
            Some((_, true)) => C_GREEN,
            Some((_, false)) => C_AMBER,
        };
        g_fill_circle(g, 54.0, 414.0, 4.0, dot_color);
        for (i, q) in lay.q_help.iter().enumerate() {
            let hov = hover == Some(Act::Help(if i == 0 { 0 } else if i == 1 { 1 } else { 2 }));
            g_fill_circle(g, q.x + q.w / 2.0, q.y + q.h / 2.0, 9.0, if hov { 0xFF262832 } else { 0xFF1B1D24 });
        }
        // card log
        g_fill_round(g, lay.card_log, 16.0, C_CARD);
        g_stroke_round(g, lay.card_log, 16.0, C_CARD_BORDER, 1.0);
        g_fill_round(g, lay.edit_log.shrink(-1.0), 10.0, 0xFF0D0E12);
    } else {
        // dim + painel de ajuda
        g_fill_rect(g, Hit { x: 0.0, y: 0.0, w: W, h: H }, 0xB8000000);
        g_fill_round(g, lay.help_panel, 18.0, 0xFF15171D);
        g_stroke_round(g, lay.help_panel, 18.0, 0xFF2E3039, 1.0);
        let close_hov = hover == Some(Act::CloseHelp);
        g_button(g, lay.help_close, BS::Ghost, true, close_hov, press == Some(Act::CloseHelp));
    }

    GdipFlush(g, 0);
    GdipDeleteGraphics(g);

    // ---- textos (GDI)
    let f = &app.fonts;
    let single = DT_SINGLELINE | DT_VCENTER;
    if !app.help {
        txt(hdc, "Extrator de Áudio", Hit { x: 28.0, y: 14.0, w: 400.0, h: 38.0 }, f.title, C_TEXT, single | DT_LEFT);
        txt(
            hdc,
            "YouTube  ·  MP3  ·  MP4  ·  M4A",
            Hit { x: 28.0, y: 54.0, w: 400.0, h: 20.0 },
            f.small,
            C_TEXT2,
            single | DT_LEFT,
        );
        txt(hdc, "?", lay.btn_help, f.body_b, C_TEXT, single | DT_CENTER);

        // card video
        txt(hdc, "Link do vídeo", Hit { x: 48.0, y: 102.0, w: 300.0, h: 18.0 }, f.small, C_TEXT2, single | DT_LEFT);
        txt(hdc, "?", lay.q_help[0], f.small_b, if hover == Some(Act::Help(0)) { C_TEXT } else { C_TEXT3 }, single | DT_CENTER);
        txt(hdc, "Formato", Hit { x: 48.0, y: 180.0, w: 120.0, h: 16.0 }, f.small, C_TEXT2, single | DT_LEFT);
        for i in 0..3 {
            let sel = app.mode.idx() == i;
            txt(
                hdc,
                MODE_LABELS[i],
                lay.seg_fmt_items[i],
                if sel { f.btn_b } else { f.btn },
                if sel { C_DARK_ON_LIGHT } else { C_TEXT2 },
                single | DT_CENTER,
            );
        }
        let q_enabled = app.mode == Mode::Mp4;
        txt(
            hdc,
            "Qualidade (MP4)",
            Hit { x: 334.0, y: 180.0, w: 180.0, h: 16.0 },
            f.small,
            if q_enabled { C_TEXT2 } else { C_TEXT3 },
            single | DT_LEFT,
        );
        for i in 0..5 {
            let sel = q_enabled && app.quality == i;
            txt(
                hdc,
                QUAL_LABELS[i],
                lay.seg_qual_items[i],
                if sel { f.btn_b } else { f.btn },
                if !q_enabled {
                    0xFF55575F
                } else if sel {
                    C_DARK_ON_LIGHT
                } else {
                    C_TEXT2
                },
                single | DT_CENTER,
            );
        }
        txt(
            hdc,
            "Baixar playlist completa",
            Hit { x: 98.0, y: 246.0, w: 200.0, h: 30.0 },
            f.body,
            C_TEXT,
            single | DT_LEFT,
        );
        txt(
            hdc,
            "·  se o link for de playlist ou canal",
            Hit { x: 282.0, y: 246.0, w: 300.0, h: 30.0 },
            f.small,
            C_TEXT3,
            single | DT_LEFT,
        );

        // CTA
        txt(hdc, "Extrair", lay.btn_go, f.btn_b, if running { 0xFF8A6C72 } else { 0xFFFFFFFF }, single | DT_CENTER);
        txt(
            hdc,
            "Atualizar yt-dlp",
            lay.btn_upd,
            f.btn,
            if running { C_TEXT3 } else { C_TEXT },
            single | DT_CENTER,
        );
        txt(hdc, "Abrir pasta", lay.btn_open, f.btn, C_TEXT, single | DT_CENTER);

        // card conta
        txt(hdc, "Conta Google", Hit { x: 48.0, y: 372.0, w: 300.0, h: 18.0 }, f.small, C_TEXT2, single | DT_LEFT);
        txt(hdc, "?", lay.q_help[1], f.small_b, if hover == Some(Act::Help(1)) { C_TEXT } else { C_TEXT3 }, single | DT_CENTER);
        let (stxt, scol) = match app.acct {
            None => ("Não conectada".to_string(), C_TEXT2),
            Some((n, true)) => (format!("Conectada  ·  login ativo  ·  {} cookies", n), C_TEXT),
            Some((n, false)) => (format!("Sessão anônima  ·  {} cookies  ·  sem login", n), C_TEXT2),
        };
        txt(hdc, &stxt, Hit { x: 66.0, y: 402.0, w: 540.0, h: 22.0 }, f.body, scol, single | DT_LEFT);
        txt(hdc, "Entrar com Google", lay.btn_login, f.btn_b, if running { C_TEXT3 } else { C_DARK_ON_LIGHT }, single | DT_CENTER);
        txt(hdc, "Capturar sessão", lay.btn_capture, f.btn, if running { C_TEXT3 } else { C_TEXT }, single | DT_CENTER);
        txt(hdc, "Importar cookies.txt", lay.btn_import, f.btn, if running { C_TEXT3 } else { C_TEXT }, single | DT_CENTER);
        txt(hdc, "Sair", lay.btn_logout, f.btn, if running { 0xFF4B4D57 } else { C_TEXT3 }, single | DT_CENTER);

        // card log
        txt(hdc, "Atividade", Hit { x: 48.0, y: 506.0, w: 200.0, h: 18.0 }, f.small, C_TEXT2, single | DT_LEFT);
        txt(hdc, "?", lay.q_help[2], f.small_b, if hover == Some(Act::Help(2)) { C_TEXT } else { C_TEXT3 }, single | DT_CENTER);

        // status
        let sc = match app.sk {
            SK::Info => C_TEXT2,
            SK::Ok => C_GREEN,
            SK::Err => C_SOFT_RED,
        };
        txt(
            hdc,
            &app.status,
            Hit { x: 28.0, y: 694.0, w: 624.0, h: 20.0 },
            f.small,
            sc,
            single | DT_LEFT | DT_END_ELLIPSIS,
        );
    } else {
        // ------- ajuda
        txt(hdc, "Guia rápido", Hit { x: 60.0, y: 52.0, w: 400.0, h: 32.0 }, f.title, C_TEXT, single | DT_LEFT);
        txt(
            hdc,
            "O que cada campo e botão faz",
            Hit { x: 60.0, y: 88.0, w: 400.0, h: 20.0 },
            f.small,
            C_TEXT3,
            single | DT_LEFT,
        );
        let view = lay.help_view;
        // medir
        let mut offs: Vec<f32> = Vec::new();
        let mut total = 0.0f32;
        for (h, b) in HELP {
            offs.push(total);
            total += measure_h(hdc, h, view.w, f.h_head) as f32 + 4.0;
            total += measure_h(hdc, b, view.w, f.h_body) as f32 + 18.0;
        }
        let max_scroll = (total - view.h).max(0.0);
        app.help_max = max_scroll;
        if app.help_scroll < 0.0 {
            let target = offs[app.help_focus.min(HELP.len() - 1)] - 8.0;
            app.help_scroll = target.clamp(0.0, max_scroll);
        }
        app.help_scroll = app.help_scroll.clamp(0.0, max_scroll);
        SaveDC(hdc);
        IntersectClipRect(
            hdc,
            view.x as i32,
            view.y as i32,
            view.right() as i32,
            view.bottom() as i32,
        );
        let mut y = view.y - app.help_scroll;
        for (i, (h, b)) in HELP.iter().enumerate() {
            let hh = measure_h(hdc, h, view.w, f.h_head) as f32;
            let bh = measure_h(hdc, b, view.w, f.h_body) as f32;
            let focused = i == app.help_focus;
            txt(
                hdc,
                h,
                Hit { x: view.x, y, w: view.w, h: hh + 4.0 },
                f.h_head,
                if focused { C_ACCENT } else { C_TEXT },
                DT_LEFT | DT_WORDBREAK,
            );
            y += hh + 4.0;
            txt(
                hdc,
                b,
                Hit { x: view.x, y, w: view.w, h: bh + 4.0 },
                f.h_body,
                0xFFB9BCC6,
                DT_LEFT | DT_WORDBREAK,
            );
            y += bh + 18.0;
        }
        RestoreDC(hdc, -1);
        // barra de rolagem
        if max_scroll > 0.0 {
            let track_h = view.h;
            let thumb_h = (track_h * (view.h / total)).max(36.0);
            let ty = view.y + (app.help_scroll / max_scroll) * (track_h - thumb_h);
            let br = CreateSolidBrush(cref(0xFF343743));
            let old = SelectObject(hdc, br as HGDIOBJ);
            RoundRect(hdc, (view.right() - 8.0) as i32, ty as i32, (view.right() + 4.0) as i32, (ty + thumb_h) as i32, 6, 6);
            SelectObject(hdc, old);
            DeleteObject(br as HGDIOBJ);
        }
        txt(hdc, "Fechar", lay.help_close, f.btn, C_TEXT, single | DT_CENTER);
        txt(
            hdc,
            "Esc fecha  ·  roda do mouse rola",
            Hit { x: 60.0, y: 640.0, w: 400.0, h: 24.0 },
            f.small,
            C_TEXT3,
            single | DT_LEFT,
        );
    }
}

// ---------------------------------------------------------------- wndproc

unsafe extern "system" fn url_edit_proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == WM_KEYDOWN {
        if wp == 0x0D {
            let hwnd = GetParent(h);
            do_extract(hwnd);
            return 0;
        }
        if wp == 0x41 && (GetKeyState(0x11) & 0x8000u16 as i16) != 0 {
            SendMessageW(h, EM_SETSEL, 0, -1);
            return 0;
        }
    }
    let prev = PREV_EDIT_PROC.with(|c| *c.borrow());
    CallWindowProcW(prev, h, msg, wp, lp)
}

unsafe fn make_font(px: i32, weight: i32, face: &str) -> HFONT {
    let f = wide(face);
    CreateFontW(
        -px,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1, // DEFAULT_CHARSET
        0,
        0,
        5, // CLEARTYPE_QUALITY
        0,
        f.as_ptr(),
    )
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x0001 => {
            // WM_CREATE
            let hinst = GetModuleHandleW(null());
            let lay = layout();
            let fonts = Fonts {
                title: make_font(30, 600, "Segoe UI Semibold"),
                body: make_font(17, 400, "Segoe UI"),
                body_b: make_font(17, 600, "Segoe UI Semibold"),
                small: make_font(15, 400, "Segoe UI"),
                small_b: make_font(15, 600, "Segoe UI Semibold"),
                btn: make_font(17, 400, "Segoe UI"),
                btn_b: make_font(17, 600, "Segoe UI Semibold"),
                log: null_mut(),
                h_head: make_font(20, 600, "Segoe UI Semibold"),
                h_body: make_font(17, 400, "Segoe UI"),
                entry: make_font(17, 400, "Segoe UI"),
            };
            let logfont = make_font(16, 400, "Consolas");
            let hand = LoadCursorW(null_mut(), 32649 as *const u16);

            // edit URL (sem borda: o visual vem do cartao desenhado)
            let eu = wide("EDIT");
            let edit_url = CreateWindowExW(
                0,
                eu.as_ptr(),
                wide("").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL,
                lay.edit_url.x as i32,
                lay.edit_url.y as i32,
                lay.edit_url.w as i32,
                lay.edit_url.h as i32,
                hwnd,
                ID_URL as HMENU,
                hinst,
                null_mut(),
            );
            SendMessageW(edit_url, WM_SETFONT, fonts.entry as usize, 1);

            let el = wide("EDIT");
            let edit_log = CreateWindowExW(
                0,
                el.as_ptr(),
                wide("").as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
                lay.edit_log.x as i32,
                lay.edit_log.y as i32,
                lay.edit_log.w as i32,
                lay.edit_log.h as i32,
                hwnd,
                ID_LOG as HMENU,
                hinst,
                null_mut(),
            );
            SendMessageW(edit_log, WM_SETFONT, logfont as usize, 1);
            let dark = wide("DarkMode_Explorer");
            SetWindowTheme(edit_log, dark.as_ptr(), null());

            let prev = SetWindowLongPtrW(edit_url, -4 /* GWLP_WNDPROC */, url_edit_proc as isize);
            PREV_EDIT_PROC.with(|c| *c.borrow_mut() = prev);

            let brush_url = CreateSolidBrush(cref(0xFF1E2027));
            let brush_log = CreateSolidBrush(cref(0xFF0D0E12));
            let brush_btnface = CreateSolidBrush(cref(0xFF0D0E11));

            BRUSHES.with(|b| *b.borrow_mut() = [brush_url, brush_log, brush_btnface]);
            APP.with(|c| {
                let mut app = c.borrow_mut();
                app.fonts = fonts;
                app.fonts.log = logfont;
                app.cursor_hand = hand;
                app.acct = cookies_info();
            });
            SetTimer(hwnd, TIMER_HOVER, 70, None);
            SetFocus(edit_url);
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let (mut mem, mut bmp) = BUFFER.with(|b| *b.borrow());
            if mem.is_null() {
                mem = CreateCompatibleDC(hdc);
                bmp = CreateCompatibleBitmap(hdc, W as i32, H as i32);
                if !mem.is_null() && !bmp.is_null() {
                    SelectObject(mem, bmp as HGDIOBJ);
                    BUFFER.with(|b| *b.borrow_mut() = (mem, bmp));
                }
            }
            if !mem.is_null() {
                APP.with(|c| {
                    let mut app = c.borrow_mut();
                    paint_impl(hwnd, mem, &mut app);
                });
                let r = ps.rc_paint;
                BitBlt(hdc, r.left, r.top, r.right - r.left, r.bottom - r.top, mem, r.left, r.top, 0x00CC_0020);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_PRINTCLIENT => {
            let hdc = wp as HDC;
            if !hdc.is_null() {
                APP.with(|c| {
                    let mut app = c.borrow_mut();
                    paint_impl(hwnd, hdc, &mut app);
                });
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_TIMER => {
            if wp == TIMER_TASK {
                on_timer_task(hwnd);
            } else if wp == TIMER_HOVER && !APP.with(|c| c.borrow().help) {
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                ScreenToClient(hwnd, &mut pt);
                let lay = layout();
                let new_hover = APP.with(|c| {
                    let app = c.borrow();
                    act_at(&app, &lay, pt.x as f32, pt.y as f32)
                });
                let changed = APP.with(|c| {
                    let mut app = c.borrow_mut();
                    let ch = app.hover != new_hover;
                    if ch {
                        app.hover = new_hover;
                    }
                    ch
                });
                if changed {
                    invalidate(hwnd);
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if APP.with(|c| c.borrow().help) {
                return 0;
            }
            let x = (lp & 0xFFFF) as i16 as f32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as f32;
            let lay = layout();
            let new_hover = APP.with(|c| {
                let app = c.borrow();
                act_at(&app, &lay, x, y)
            });
            let changed = APP.with(|c| {
                let mut app = c.borrow_mut();
                let ch = app.hover != new_hover;
                if ch {
                    app.hover = new_hover;
                }
                ch
            });
            if changed {
                invalidate(hwnd);
            }
            0
        }
        WM_LBUTTONDOWN => {
            SetFocus(hwnd);
            let x = (lp & 0xFFFF) as i16 as f32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as f32;
            let lay = layout();
            let z = APP.with(|c| {
                let mut app = c.borrow_mut();
                let z = act_at(&app, &lay, x, y);
                app.pressed = z;
                if app.help && z.is_none() {
                    // clique fora do painel fecha a ajuda
                    app.pressed = Some(Act::CloseHelp);
                }
                app.pressed
            });
            if z.is_some() {
                invalidate(hwnd);
            }
            0
        }
        WM_LBUTTONUP => {
            let x = (lp & 0xFFFF) as i16 as f32;
            let y = ((lp >> 16) & 0xFFFF) as i16 as f32;
            let lay = layout();
            let (pressed, hit) = APP.with(|c| {
                let mut app = c.borrow_mut();
                let p = app.pressed.take();
                let hit = act_at(&app, &lay, x, y);
                (p, hit)
            });
            invalidate(hwnd);
            match (pressed, hit) {
                (Some(p), Some(h)) if p == h => do_act(hwnd, h),
                (Some(Act::CloseHelp), None) => {
                    if APP.with(|c| c.borrow().help) {
                        close_help(hwnd);
                    }
                }
                _ => {}
            }
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            let mut need = false;
            APP.with(|c| {
                let mut app = c.borrow_mut();
                if app.help {
                    app.help_scroll = (app.help_scroll - delta * 56.0).clamp(0.0, app.help_max);
                    need = true;
                }
            });
            if need {
                invalidate(hwnd);
            }
            0
        }
        WM_SETCURSOR => {
            let is_client = (lp & 0xFFFF) == 1;
            if is_client {
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                ScreenToClient(hwnd, &mut pt);
                let lay = layout();
                let is_zone = APP.with(|c| {
                    let app = c.borrow();
                    if app.help {
                        true
                    } else {
                        act_at(&app, &lay, pt.x as f32, pt.y as f32).is_some()
                    }
                });
                if is_zone {
                    let hand = APP.with(|c| c.borrow().cursor_hand);
                    SetCursor(hand);
                    return 1;
                }
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_COMMAND => {
            let code = ((wp >> 16) & 0xFFFF) as u32;
            if code == 0x0100 || code == 0x0200 {
                invalidate(hwnd);
            }
            0
        }
        WM_KEYDOWN => {
            if wp == 0x1B && APP.with(|c| c.borrow().help) {
                close_help(hwnd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_CTLCOLOREDIT => {
            let ctl = lp as HWND;
            if ctl == GetDlgItem(hwnd, ID_URL) {
                SetTextColor(wp as HDC, cref(C_TEXT));
                SetBkColor(wp as HDC, cref(0xFF1E2027));
                let b = BRUSHES.with(|b| b.borrow()[0] as usize);
                return b as isize;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_CTLCOLORSTATIC => {
            let ctl = lp as HWND;
            if ctl == GetDlgItem(hwnd, ID_LOG) {
                SetTextColor(wp as HDC, cref(0xFFC7C9D1));
                SetBkColor(wp as HDC, cref(0xFF0D0E12));
                let b = BRUSHES.with(|b| b.borrow()[1] as usize);
                return b as isize;
            }
            let b = BRUSHES.with(|b| b.borrow()[2] as usize);
            b as isize
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_TASK);
            KillTimer(hwnd, TIMER_HOVER);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn apply_backdrop(hwnd: HWND) -> bool {
    // janela opaca (fundo pintado por nos); aqui so deixamos a barra de titulo escura e coesa
    let one: u32 = 1;
    let hr = DwmSetWindowAttribute(hwnd, 20, &one as *const u32 as *const c_void, 4);
    if hr != 0 {
        DwmSetWindowAttribute(hwnd, 19, &one as *const u32 as *const c_void, 4);
    }
    // cor da barra de titulo (Win11): #101217 -> COLORREF 0x00171210
    let cap: u32 = 0x00171210;
    let _ = DwmSetWindowAttribute(hwnd, 35, &cap as *const u32 as *const c_void, 4);
    // cor da borda da janela: #262933 -> COLORREF 0x00332926
    let bcol: u32 = 0x00332926;
    let _ = DwmSetWindowAttribute(hwnd, 34, &bcol as *const u32 as *const c_void, 4);
    false
}

unsafe fn run_gui() -> i32 {
    let hinst = GetModuleHandleW(null());
    // GDI+
    let mut token: usize = 0;
    let input = GDIPLUS_STARTUP_INPUT {
        version: 1,
        callback: null_mut(),
        suppress_bg: 0,
        suppress_codecs: 0,
    };
    if GdiplusStartup(&mut token, &input, null_mut()) != 0 {
        return 1;
    }
    let cls_name = wide("ExtratorAudioAcrylic");
    let wc = WNDCLASSEXW {
        cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfn_wndproc: Some(wnd_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: hinst,
        h_icon: LoadIconW(null_mut(), 32512 as *const u16),
        h_cursor: LoadCursorW(null_mut(), 32512 as *const u16),
        hbr_background: null_mut(), // sem fundo: o acrilico aparece nas areas nao pintadas
        lpsz_menu_name: null(),
        lpsz_class_name: cls_name.as_ptr(),
        h_icon_sm: LoadIconW(null_mut(), 32512 as *const u16),
    };
    if RegisterClassExW(&wc) == 0 {
        return 1;
    }
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: W as i32,
        bottom: H as i32,
    };
    AdjustWindowRectEx(&mut rc, style, 0, 0);
    let sw = GetSystemMetrics_SM_CXSCREEN();
    let sh = GetSystemMetrics_SM_CYSCREEN();
    let ww = rc.right - rc.left;
    let wh = rc.bottom - rc.top;
    let x = ((sw - ww) as f32 / 2.0).max(0.0) as i32;
    let y = ((sh - wh) as f32 / 3.0).max(0.0) as i32;
    let title = wide("Extrator de Audio");
    let hwnd = CreateWindowExW(
        0,
        cls_name.as_ptr(),
        title.as_ptr(),
        style,
        x,
        y,
        ww,
        wh,
        null_mut(),
        null_mut(),
        hinst,
        null_mut(),
    );
    if hwnd.is_null() {
        return 1;
    }
    let ok = apply_backdrop(hwnd);
    APP.with(|c| c.borrow_mut().backdrop_ok = ok);
    ShowWindow(hwnd, 5);
    UpdateWindow(hwnd);
    let mut m: MSG = std::mem::zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    0
}

fn GetSystemMetrics_SM_CXSCREEN() -> i32 {
    unsafe { GetSystemMetrics(0) }
}
fn GetSystemMetrics_SM_CYSCREEN() -> i32 {
    unsafe { GetSystemMetrics(1) }
}

#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(index: i32) -> i32;
}

// ---------------------------------------------------------------- CLI

fn cli_main(args: &[String]) -> i32 {
    unsafe {
        AttachConsole(0xFFFF_FFFF);
    }
    let mut mode = Mode::Mp3;
    let mut qual_idx: usize = 0;
    let mut playlist = false;
    let mut out: Option<PathBuf> = None;
    let mut update = false;
    let mut url: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cli" => {}
            "--mp3" => mode = Mode::Mp3,
            "--mp4" => mode = Mode::Mp4,
            "--m4a" => mode = Mode::M4a,
            "--playlist" => playlist = true,
            "--update" | "-U" => update = true,
            "--quality" => {
                i += 1;
                let q = args.get(i).cloned().unwrap_or_default();
                qual_idx = match q.as_str() {
                    "2160" | "4k" => 0,
                    "1080" => 1,
                    "720" => 2,
                    "480" => 3,
                    "360" => 4,
                    _ => 0,
                };
            }
            "--out" => {
                i += 1;
                out = args.get(i).map(PathBuf::from);
            }
            "--paths" => {
                println!("exe       : {}", exe_dir().to_string_lossy());
                println!("bin       : {}", bin_dir().to_string_lossy());
                println!("yt-dlp    : {}", yt_dlp_exe().to_string_lossy());
                println!("yt-dlp ok : {}", yt_dlp_exe().exists());
                println!("ffmpeg ok : {}", bin_dir().join("ffmpeg.exe").exists());
                println!("ffprobe ok: {}", bin_dir().join("ffprobe.exe").exists());
                println!("saida     : {}", out_dir().to_string_lossy());
                println!("cookies   : {}", cookies_path().to_string_lossy());
                match cookies_info() {
                    Some((n, aut)) => println!(
                        "conta     : {} cookies ({})",
                        n,
                        if aut { "autenticada" } else { "anonima/sem login" }
                    ),
                    None => println!("conta     : nao conectada"),
                }
                println!(
                    "navegador : {}",
                    find_browser().map(|(_, n)| n).unwrap_or_else(|| "nenhum".to_string())
                );
                return 0;
            }
            "--version" => {
                println!("ExtratorAudio 1.2.0");
                return 0;
            }
            other => {
                if other.starts_with("http://") || other.starts_with("https://") {
                    url = Some(other.to_string());
                } else if other.starts_with("--") {
                    eprintln!("Opcao desconhecida: {}", other);
                    return 2;
                }
            }
        }
        i += 1;
    }
    let exe = yt_dlp_exe();
    if !exe.exists() {
        eprintln!("yt-dlp.exe nao encontrado em {}", exe.to_string_lossy());
        return 2;
    }
    let cmd_args: Vec<String> = if update {
        vec!["-U".into(), "--no-colors".into()]
    } else {
        let url = match url {
            Some(u) => u,
            None => {
                eprintln!("Uso: ExtratorAudio.exe --cli [--mp3|--mp4|--m4a] [--quality 1080] [--playlist] [--out PASTA] URL");
                return 2;
            }
        };
        let od = out.unwrap_or_else(out_dir);
        let _ = fs::create_dir_all(&od);
        build_args(mode, &url, qual_idx, playlist, &od)
    };
    match Command::new(&exe).args(&cmd_args).status() {
        Ok(st) => st.code().unwrap_or(1),
        Err(e) => {
            eprintln!("falha ao executar yt-dlp: {}", e);
            2
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--cli" || a == "--paths" || a == "--version") {
        let code = cli_main(&args);
        std::process::exit(code);
    }
    let code = unsafe { run_gui() };
    std::process::exit(code);
}
