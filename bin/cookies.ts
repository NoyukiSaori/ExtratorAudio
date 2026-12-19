// Le os cookies de uma instancia do Chrome/Edge aberta com --remote-debugging-port
// e grava em formato Netscape (cookies.txt) para uso pelo yt-dlp.
// Uso: deno run --allow-net=127.0.0.1:<porta> --allow-write=<saida> cookies.ts <porta> <saida> [--resumo]
const port: string = Deno.args[0];
const out: string = Deno.args[1];
const resumo: boolean = Deno.args.includes("--resumo");

const meta: any = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const ws = new WebSocket(meta.webSocketDebuggerUrl);
const pending = new Map<number, (m: any) => void>();
let seq = 1;

ws.onmessage = (ev: MessageEvent) => {
  let msg: any;
  try {
    msg = JSON.parse(ev.data as string);
  } catch {
    return;
  }
  if (msg.id && pending.has(msg.id)) {
    const fn = pending.get(msg.id)!;
    pending.delete(msg.id);
    fn(msg);
  }
};

function send(method: string, params: Record<string, unknown> = {}): Promise<any> {
  return new Promise((resolve) => {
    const id = seq++;
    pending.set(id, resolve);
    ws.send(JSON.stringify({ id, method, params }));
  });
}

await new Promise<void>((resolve, reject) => {
  ws.onopen = () => resolve();
  ws.onerror = () => reject(new Error("falha ao conectar no WebSocket do navegador"));
});

const resp: any = await send("Storage.getCookies");
if (!resp.result || !resp.result.cookies) {
  console.error("erro do navegador: " + JSON.stringify(resp.error ?? resp));
  Deno.exit(3);
}

const dominios: string[] = ["google.com", "google.com.br", "youtube.com", "googlevideo.com", "googleusercontent.com", "gstatic.com"];
const cookies: any[] = resp.result.cookies.filter((c: any) => {
  const d = String(c.domain ?? "").replace(/^\./, "");
  return dominios.some((x) => d === x || d.endsWith("." + x));
});

const linhas: string[] = [
  "# Netscape HTTP Cookie File",
  "# gerado por ExtratorAudio em " + new Date().toISOString(),
  "",
];
let gravados = 0;
for (const c of cookies) {
  if (c.value === undefined || c.value === null) continue;
  const dom = String(c.domain);
  const flag = dom.startsWith(".") ? "TRUE" : "FALSE";
  const path = String(c.path || "/");
  const secure = c.secure ? "TRUE" : "FALSE";
  const exp = typeof c.expires === "number" && c.expires > 0 ? Math.floor(c.expires) : 0;
  const nome = String(c.name);
  const valor = String(c.value);
  if (/[\t\r\n]/.test(nome) || /[\t\r\n]/.test(valor) || /[\t\r\n]/.test(dom)) continue;
  linhas.push([dom, flag, path, secure, exp, nome, valor].join("\t"));
  gravados++;
}
await Deno.writeTextFile(out, linhas.join("\n") + "\n");
if (resumo) {
  console.log(`RESUMO cookies=${gravados}`);
}
ws.close();
Deno.exit(0);
