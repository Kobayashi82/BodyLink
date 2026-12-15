// node bl.mjs '<cmd>' '<json args>' : llama a una orden de BodyLink por su WebView.
const [cmd, args = "{}"] = process.argv.slice(2);
const p = (await (await fetch("http://127.0.0.1:9334/json")).json()).find((x) => x.url.includes("tauri.localhost") && !x.url.includes("panel"));
const ws = new WebSocket(p.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
ws.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params: { expression: `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${args}).then(JSON.stringify)`, awaitPromise: true, returnByValue: true } }));
ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id === 1) { console.log(d.result?.result?.value ?? JSON.stringify(d.result).slice(0, 400)); process.exit(0); } });
