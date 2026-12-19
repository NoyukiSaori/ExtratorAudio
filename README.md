# ExtratorAudio

Programa portátil para Windows que extrai o áudio (MP3 / M4A) ou o vídeo (MP4) de qualquer vídeo do YouTube.
GUI nativa em Rust + Win32 (GDI/GDI+), tema escuro "preto acrílico", **sem instalação, sem administrador, sem Python, sem .NET e sem crates externos**.

![Janela principal](docs/screenshots/principal.png)

## Recursos

- **Formatos**: MP3 (áudio convertido, VBR de melhor qualidade), MP4 (vídeo H.264/AAC com qualidade até 1080p/720p/480p/360p ou "Melhor") e M4A (áudio original AAC sem recomprimir).
- **Playlist completa**: opcional; desligado baixa só o vídeo do link.
- **Conta Google (login opcional)**: conecta a sua sessão do YouTube para vídeos privados, restritos por idade, de membros e para passar pela verificação anti-bot ("Sign in to confirm you're not a bot").
- **Atualizar yt-dlp** com um clique — o YouTube muda com frequência.
- **Guia rápido embutido** (botão `?` no canto e em cada cartão) explicando o que cada campo e botão faz; `Esc` fecha, roda do mouse rola.
- **Log incremental sem piscar** (buffer duplo + atualização parcial do controle).
- **Modo CLI** para automação (`--cli`, `--paths`, `--update`).
- **Leve**: executável de ~460 KB, ~15 MB de RAM em uso. Sem WebView2/Electron/Tauri de propósito.

| Concluído | Guia rápido |
|---|---|
| ![Concluído](docs/screenshots/concluido.png) | ![Guia](docs/screenshots/guia.png) |

## Download e uso

1. Baixe **`ExtratorAudio-1.2.0.zip`** em **Releases** — é o pacote completo, com todos os binários dentro (yt-dlp, ffmpeg, ffprobe, deno). Extraia para qualquer pasta.
2. Execute **`ExtratorAudio.exe`**, cole o link do vídeo, escolha o formato e clique em **Extrair**. O arquivo final vai para a pasta `saida` ao lado do programa.
3. Pronto — nada para instalar. O botão **?** abre o guia rápido que explica cada campo e botão.

SHA-256 do zip: `88ce89c80be4b01ea550ed4143985d8f800250b5e2fbb2911412626a9901d00c`

O `LEIA-ME.txt` traz o manual completo (login passo a passo, privacidade dos cookies, limitações, CLI, hashes e licenças).

### Login (opcional)

O Google bloqueia login em navegadores embutidos, então o fluxo é:

1. **Entrar com Google** — abre o Chrome/Edge instalado com um perfil dedicado do programa (a senha é digitada no navegador, direto no Google; o programa nunca a vê).
2. Faça login na janela aberta.
3. **Capturar sessão** — um script Deno embutido lê os cookies de `google.com`/`youtube.com` via protocolo de depuração local (127.0.0.1) e grava `%LOCALAPPDATA%\ExtratorAudio\cookies.txt`, usado automaticamente pelo yt-dlp (`--cookies`).
4. **Sair** apaga o `cookies.txt` e o perfil dedicado.

Também há **Importar cookies.txt** (formato Netscape, para quem usa Firefox ou outra extensão exportadora).

## Estrutura do repositório

```
src/main.rs                 GUI nativa Win32 (Rust, só std) + lógica (yt-dlp, login/CDP, CLI)
bin/cookies.ts              script Deno que extrai os cookies da janela de login (CDP -> cookies.txt)
obter_componentes.cmd/.ps1  baixa e verifica (SHA-256) yt-dlp, ffmpeg, ffprobe e deno
LEIA-ME.txt                 manual completo
LICENCAS/                   licenças de componentes de terceiros
docs/screenshots/           capturas de tela usadas neste README
.github/workflows/build.yml compila no Windows e publica o pacote leve em Releases (tags v*)
```

Binários de terceiros e zips **não** são versionados (`.gitignore`); são baixados pelo script com hash fixo ou anexados em Releases.

## Compilando

Requisitos: Rust estável (`rustup`) e Windows 10/11 x64. Sem crates externos.

```powershell
cargo build --release
# saída: target\release\ExtratorAudio.exe
```

Para montar o pacote completo (igual ao do Release): rode `obter_componentes.cmd` uma vez para baixar os binários para `bin\` (o script confere o SHA-256 de cada um) e junte `ExtratorAudio.exe`, `LEIA-ME.txt`, a pasta `bin\` completa (com `cookies.ts` e os `.exe`) e `LICENCAS\` numa pasta `ExtratorAudio`.

O workflow `build-windows` compila a cada push/PR e gera o artefato; quando uma tag `v*` é criada, ele baixa os componentes verificados, monta `ExtratorAudio-<tag>.zip` e publica no Release.

## Detalhes técnicos

- **Argumentos yt-dlp**: `--ignore-config --newline --no-colors --no-mtime --encoding utf-8 --windows-filenames --retries 10 --fragment-retries 10 --ffmpeg-location bin -o "saida\%(title)s [%(id)s].%(ext)s"`, mais:
  - MP3: `-x --audio-format mp3 --audio-quality 0`
  - M4A: `-f ba[ext=m4a]/ba/b -x --audio-format m4a --audio-quality 0`
  - MP4: `-f bv*+ba/b --merge-output-format mp4 -S res:<altura>,ext:mp4:m4a`
  - `--js-runtimes deno:<bin>\deno.exe` (exigido pelo yt-dlp atual para desafios do YouTube)
  - `--extractor-args youtube:player_client=default,android_vr,web_embedded` (fallback para redes marcadas pelo YouTube)
  - `--cookies <cookies.txt>` quando há sessão salva
- **Threads**: o processo filho roda numa thread; o log chega ao GUI por `Arc<Mutex<Shared>>` drenado por `SetTimer` (150 ms) e pintado num DC de memória com `BitBlt` apenas da região suja.
- **Sem dependências**: apenas `user32`, `gdi32`, `gdiplus`, `shell32`, `comdlg32`, `dwmapi`, `uxtheme`, `kernel32` e stubs UCRT do Windows 10/11.

## Hashes dos componentes baixados pelo script

| Componente | Versão | SHA-256 |
|---|---|---|
| `yt-dlp.exe` | 2026.12.12 | `4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6` |
| `ffmpeg-9.1-essentials_build.zip` | 9.1 | `b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd` |
| `ffmpeg.exe` | 9.1 | `ed8f66cb877087a96f5bbb40a2944f0e764f2ad8870d5cb647360d912e62bc07` |
| `ffprobe.exe` | 9.1 | `df0199f606faa88e9ad192732a7c3987acfb647663534c297772e17730611a08` |
| `deno-x86_64-pc-windows-msvc.zip` | 2.9.9 | `efdeb5d780faba02b4af2dddaaae6b360c188f97f0e43774df56e0240b7aeade` |
| `deno.exe` | 2.9.9 | `0c4af03c7512cd49fb3133539a75d4df13359ea4dc60fbf0029c8303ec061b88` |

## Limitações conhecidas

- Em redes marcadas pelo YouTube (IP de datacenter/VPN), mesmo com cookies anônimos o YouTube pode exigir login; o fallback de clientes costuma liberar o vídeo em 240–360p.
- Vídeos privados, de membros ou restritos por idade só com conta conectada que tenha acesso.
- MP4 prioriza H.264/AAC para compatibilidade; se o vídeo só tiver VP9/AV1 na altura pedida, a qualidade fica limitada ao que existir em MP4.
- O executável não é assinado digitalmente (não há certificado de code signing); o Windows SmartScreen mostra "editor desconhecido" no primeiro uso → *Mais informações → Executar assim mesmo*.

## Aviso de uso

Use apenas para conteúdo que você tem direito de baixar (seus próprios vídeos, domínio público, Creative Commons ou com autorização). Respeite os termos de serviço do YouTube e a legislação de direitos autorais aplicável.

## Licença

Código deste repositório: MIT (veja `LICENSE`). Componentes de terceiros baixados pelo script mantêm suas licenças: yt-dlp (Unlicense), FFmpeg (GPLv3 — texto em `LICENCAS/ffmpeg-license.txt`), Deno (MIT).
