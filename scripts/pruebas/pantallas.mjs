// node scripts/pruebas/pantallas.mjs <carpeta>: la ventana y el panel con datos inventados, en los dos temas, sin abrir BodyLink.
// Guarda una captura de cada estado y apunta los textos e iconos con poco contraste, lo que se sale de la ventana y los fallos.
// Al final pulsa los botones importantes y comprueba qué orden mandan.
// Antes, en ui: npm run build. Con el filtro como segundo argumento, solo las que lo lleven en el nombre (inicio, pabellon…).
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, extname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [carpeta = "capturas", filtro = ""] = process.argv.slice(2);
mkdirSync(carpeta, { recursive: true });
const dist = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "ui", "dist");
const TIPOS = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css" };
const web = createServer((q, r) => {
  const p = new URL(q.url, "http://x").pathname;
  try {
    const d = readFileSync(join(dist, p === "/" ? "index.html" : p));
    r.writeHead(200, { "Content-Type": TIPOS[extname(p) || ".html"] ?? "application/octet-stream" }).end(d);
  } catch { r.writeHead(404).end(); }
}).listen(0);
const raiz = `http://127.0.0.1:${web.address().port}/`;

// ---------- Los datos ----------
const pad = (x = {}) => ({ buttons: 0, lt: 0, rt: 0, lx: 0, ly: 0, rx: 0, ry: 0, ...x });
const belt = (phase, speed = 0, incline = 0) => ({ phase, speed, incline, meters: 1840, seconds: 1500, at: 1 });
const estado = (x = {}) => ({
  vivo: { real: pad(), fuente: "Stadia", steam: false, virtualPad: pad(), virtualSlot: 0, virtualError: null, belt: belt("idle"), nota: null, ordenes: [], game: null, abierto: null, activo: false, ...x.vivo },
  enlace: { kfitness: true, cinta: true, guiada: false, belt: null, error: null, ...x.enlace },
  motor: { mode: "walk", paused: false, target: 0, standing: false, free: false, hands: false, fleeing: false, tired: false, locked: false, sprinting: false, real: 0, seen: true, ...x.motor },
  sim: !!x.sim,
});
const juego = (x = {}) => ({ combat: false, dialog: false, mounted: false, speed: 6.6, height: 0, slope: 9, stamina: 0.82, at: 1, ...x });
const TILT = { part: 0.33, meters: 10, every: 20, step: 2, hold: 4 };
const tuning = (x = {}) => ({ trotAt: 3.15, sprintAt: 5.92, stickWalk: 0.55, sprint: "L3", sprintStyle: "hold", tilt: TILT, ...x });
const JUEGOS = [["kcd2", "Kingdom Come: Deliverance II", "Henry", false], ["rdr2", "Red Dead Redemption 2", "Arthur", true], ["ds", "Death Stranding", "Sam", false], ["ds2", "Death Stranding 2", "Sam", false], ["", "Los demás juegos", "El personaje", false]].map(([id, name, who, changed]) => ({ id, name, who, changed, tuning: tuning(id === "rdr2" ? { sprint: "A", sprintStyle: "tap" } : {}), base: tuning({ stickWalk: 0.4 }), factory: id === "ds2" ? tuning({ stickWalk: 0.3 }) : null }));
const CONFIG = { run: 8, maxSpeed: 8.5, maxIncline: 15, slope: true, rest: true, tilt: TILT, sprintAt: 5.92, trotAt: 3.15, stickWalk: 0.55, step: 0.5, throttle: 1, beltRate: 0.8, brakeRate: 0.8, beep: true, startHidden: false, closeHides: true, hideInGame: false, anyGame: false, camera: true, cameraWait: 4, padMouse: true, padMouseSpeed: 1, panelScreen: "", panelInGame: false, games: { rdr2: JUEGOS[1].tuning }, defaults: { ds2: tuning() }, buttons: { run: "L3", pause: "Stadia", hands: "Asistente", dpadSpeed: false, sprint: "L3", sprintStyle: "hold" } };
const puntos = Array.from({ length: 300 }, (_, i) => ({ t: (i + 1) * 5, speed: 3 + 2 * Math.sin(i / 20) + (i > 150 && i < 200 ? 2.5 : 0), incline: Math.max(0, Math.round(5 * Math.sin(i / 35))) }));
const BASE = { config: CONFIG, juegos: JUEGOS, sesion: { total: { seconds: 0, meters: 0, climbed: 0, top: 0 }, points: [] }, oculto: { instalado: true, activo: true, permitido: true, mando: true, steam: false }, pantallas: [{ id: "a", nombre: "1: 2560 × 1440 (principal)" }, { id: "b", nombre: "2: 1920 × 1080" }], con_windows: false };
const ANDADA = { total: { seconds: 1500, meters: 1840, climbed: 31, top: 7.5 }, points: puntos };
const kcd = { abierto: "kcd2", activo: true };
const andando = estado({ vivo: { ...kcd, belt: belt("running", 4.5, 3), virtualPad: pad({ ly: 18000 }), game: juego(), ordenes: ["4,5 km/h, 3 %", "4,0 km/h, 3 %", "Arrancar"] }, motor: { target: 4.5, real: 4.2 } });
const clic = (t) => `[...document.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith(${JSON.stringify(t)}))?.click()`;

/** Nombre, dirección, estado, y lo que cambie: otros datos, qué pulsar antes, sobre qué poner el ratón, la ventana. */
const CASOS = [
  ["inicio-listo", "", estado()],
  ["inicio-falta", "", estado({ vivo: { real: null, belt: null }, enlace: { cinta: false } }), { raton: ".conexion:nth-child(6)" }],
  ["inicio-andando", "", andando, { sesion: ANDADA, raton: ".conexion:nth-child(4)" }],
  ["inicio-esprintando", "", estado({ vivo: { ...kcd, belt: belt("running", 8), game: juego({ speed: 22, slope: -4, stamina: 0.2 }) }, motor: { target: 8, real: 8, mode: "run", sprinting: true } }), { sesion: ANDADA, raton: ".b-estado .accion" }],
  ["inicio-cansado", "", estado({ vivo: { ...kcd, belt: belt("running", 5.8, 5), game: juego({ stamina: 0.04 }) }, motor: { target: 5.8, real: 6.6, tired: true, seen: false } }), { sesion: ANDADA }],
  ["inicio-combate", "", estado({ vivo: { ...kcd, belt: belt("running", 0.8), game: juego({ combat: true, speed: 0, slope: 0 }) }, motor: { target: 0.8, real: 0.8, free: true } }), { sesion: ANDADA }],
  ["inicio-mal", "", estado({ vivo: { ...kcd, real: null, belt: null, virtualError: "No está instalado ViGEmBus" }, enlace: { kfitness: false, cinta: false } }), { oculto: { instalado: true, activo: false, permitido: true, mando: true } }],
  ["inicio-pausa", "", estado({ vivo: { ...kcd, belt: belt("paused"), nota: "La cinta está en pausa." }, motor: { paused: true } })],
  ["inicio-estrecha", "", andando, { sesion: ANDADA, ancho: 760 }],
  ["juegos", "juegos", estado()],
  ["juegos-abierto", "juegos", andando, { pulsa: `document.querySelectorAll(".combo-boton")[0].click()` }],
  ["juegos-propio", "juegos", estado(), { pulsa: clic("Red Dead") }],
  ["juegos-fabrica", "juegos", estado(), { pulsa: clic("Death Stranding 2") }],
  ["juegos-estrecha", "juegos", estado(), { ancho: 760 }],
  ["mando", "mando", estado({ vivo: { real: null, belt: null }, enlace: { cinta: false } })],
  ["mando-simulada", "mando", estado({ sim: true, vivo: { activo: true, real: pad({ ly: 26000, buttons: 0x1140, lt: 160 }), virtualPad: pad({ ly: 32767, buttons: 0x1040 }), belt: belt("running", 6.4, 2), ordenes: ["6,4 km/h, 2 %", "Arrancar"] }, motor: { mode: "run", sprinting: true, real: 6.4, target: 6.4 } }), { raton: ".en-cinta .accion" }],
  ["mando-steam", "mando", estado({ vivo: { fuente: "Steam Controller", real: pad({ ly: 20000, buttons: 0x191000 }) } })],
  ["inicio-receptor", "", estado({ vivo: { fuente: "Steam Controller" } }), { oculto: { instalado: true, activo: true, permitido: true, mando: true, steam: true } }],
  ["mando-estrecha", "mando", estado({ sim: true, vivo: { activo: true, belt: belt("running", 6.4, 2) } }), { ancho: 760 }],
  ...["Aspecto", "Cinta", "Botones", "Panel", "Programa"].map((t) => [`ajustes-${t.toLowerCase()}`, "ajustes", estado(), { pulsa: clic(t) + (t === "Botones" || t === "Panel" ? `;setTimeout(() => document.querySelector(".combo-boton").click(), 100)` : "") }]),
  ["ajustes-steam", "ajustes", estado({ vivo: { fuente: "Steam Controller", steam: true } }), { pulsa: clic("Botones") }],
  ["ajustes-estrecha", "ajustes", estado(), { ancho: 760 }],
  ["panel-andando", "panel", andando, { sesion: ANDADA, ancho: 1920, alto: 1080 }],
  ["panel-cansado", "panel", estado({ vivo: { ...kcd, belt: belt("running", 5.8, 5), game: juego({ stamina: 0.04 }) }, motor: { target: 5.8, real: 6.6, tired: true, seen: false } }), { sesion: ANDADA, ancho: 1920, alto: 1080 }],
  ["panel-sin-camara", "panel", andando, { sesion: ANDADA, config: { ...CONFIG, camera: false }, ancho: 1920, alto: 1080 }],
  ["panel-mal", "panel", estado({ vivo: { ...kcd, belt: null } }), { ancho: 1920, alto: 1080 }],
];

// ---------- El navegador ----------
const puerto = 9600 + Math.floor(Math.random() * 300);
const chrome = spawn("C:/Program Files/Google/Chrome/Application/chrome.exe", ["--headless=new", `--remote-debugging-port=${puerto}`, `--user-data-dir=${mkdtempSync(join(tmpdir(), "bl-"))}`, "about:blank"], { stdio: "ignore" });
const espera = (ms) => new Promise((r) => setTimeout(r, ms));
let tabs;
for (let i = 0; i < 50 && !tabs; i++) try { tabs = await (await fetch(`http://127.0.0.1:${puerto}/json`)).json(); } catch { await espera(200); }
const ws = new WebSocket(tabs.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0;
const pendientes = new Map(), fallos = [];
ws.addEventListener("message", ({ data }) => {
  const m = JSON.parse(data);
  if (m.method === "Runtime.exceptionThrown") fallos.push(`FALLO ${JSON.stringify(m.params.exceptionDetails).slice(0, 300)}`);
  if (m.method === "Runtime.consoleAPICalled" && ["error", "warning"].includes(m.params.type)) fallos.push(`CONSOLA ${JSON.stringify(m.params.args.map((a) => a.value ?? a.description)).slice(0, 300)}`);
  if (pendientes.has(m.id)) (pendientes.get(m.id)(m), pendientes.delete(m.id));
});
const cdp = (method, params = {}) => new Promise((r) => (pendientes.set(++id, r), ws.send(JSON.stringify({ id, method, params }))));
const ev = async (expression) => (await cdp("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result.result?.value;
await cdp("Page.enable");
await cdp("Runtime.enable");

/** El contraste de cada texto y cada icono con lo que tiene detrás, y lo que no cabe. */
const REVISA = `(() => {
  const P = (c) => { const m = c.match(/[\\d.]+(e-?\\d+)?/g); if (!m) return null; const k = c.startsWith("color(") ? 255 : 1; return { r: +m[0] * k, g: +m[1] * k, b: +m[2] * k, a: m[3] === undefined ? 1 : +m[3] }; };
  const L = (c) => { const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b); };
  const mezcla = (x, y) => ({ r: x.r * x.a + y.r * (1 - x.a), g: x.g * x.a + y.g * (1 - x.a), b: x.b * x.a + y.b * (1 - x.a), a: 1 });
  const fondo = (el) => { const capas = []; for (let e = el; e; e = e.parentElement) { const c = P(getComputedStyle(e).backgroundColor); if (c && c.a > 0) { capas.push(c); if (c.a >= 1) break; } } let c = { r: 255, g: 255, b: 255, a: 1 }; for (const x of capas.reverse()) c = mezcla(x, c); return c; };
  const out = [], visto = new Set();
  const mira = (el, color, que, minimo) => {
    const r = el.getBoundingClientRect();
    if (r.width < 2 || r.height < 2) return;
    for (let e = el; e; e = e.parentElement) if (+getComputedStyle(e).opacity < 0.5) return;
    const f = fondo(el), c = P(color);
    if (!c) return;
    const a = L(mezcla(c, f)), b = L(f), ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    if (ratio < minimo && !visto.has(que)) (visto.add(que), out.push("contraste " + ratio.toFixed(2) + ": " + que.slice(0, 50)));
  };
  for (const el of document.querySelectorAll("body *")) {
    if (el.closest("svg") && el.tagName !== "svg") continue;
    const s = getComputedStyle(el);
    if (el.tagName === "svg") { if (s.stroke !== "none" && !el.closest(".logo")) mira(el.parentElement, s.color, "[icono] " + (el.closest("[aria-label]")?.getAttribute("aria-label") ?? el.parentElement.className), 3); continue; }
    const t = [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent.trim()).join(" ").trim();
    if (!t) continue;
    mira(el, s.color, t, 4.5);
    const r = el.getBoundingClientRect();
    if (r.width && (r.right > document.documentElement.clientWidth + 1 || r.left < -1)) out.push("se sale: " + t.slice(0, 50));
    if (el.scrollWidth > el.clientWidth + 1 && s.overflow === "hidden" && s.textOverflow !== "ellipsis") out.push("cortado: " + t.slice(0, 50));
  }
  if (document.documentElement.scrollWidth > document.documentElement.clientWidth) out.push("la página es más ancha que la ventana");
  return out;
})()`;

/** Los datos, en lugar de los de BodyLink, antes de cargar la página. Lo que se le pide se apunta en `ordenes`. */
const pon = async (tema, datos) => (await cdp("Page.addScriptToEvaluateOnNewDocument", { source: `if (location.protocol === "http:") { localStorage.setItem("tema", "${tema}"); sessionStorage.clear(); { const d = ${JSON.stringify(datos)}; window.ordenes = []; window.__TAURI_INTERNALS__ = { invoke: async (c, a) => (c in d ? d[c] : (window.ordenes.push([c, a]), c === "guarda_config" ? (d.config = a.config) : null)) }; } }` })).result.identifier;

let guion;
let mal = 0;
for (const tema of ["piscina", "pabellon"]) for (const [nombre, ruta, e, x = {}] of CASOS) {
  const n = `${nombre}-${tema}`;
  if (!n.includes(filtro)) continue;
  const { ancho = 1180, alto = 820, pulsa, raton, ...otros } = x;
  const datos = { ...BASE, ...otros, estado: e };
  if (guion) await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: guion });
  guion = await pon(tema, datos);
  await cdp("Emulation.setDeviceMetricsOverride", { width: ancho, height: alto, deviceScaleFactor: 1, mobile: false });
  await cdp("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  await cdp("Page.navigate", { url: "about:blank" });
  await cdp("Page.navigate", { url: `${raiz}#${ruta}` });
  await espera(1600);
  if (pulsa) (await ev(pulsa), await espera(400));
  if (raton) {
    const r = await ev(`(() => { const r = document.querySelector(${JSON.stringify(raton)}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    await cdp("Input.dispatchMouseEvent", { type: "mouseMoved", x: r[0], y: r[1] });
    await espera(500);
  }
  const avisos = [...(await ev(REVISA)), ...fallos.splice(0)];
  mal += avisos.length;
  console.log(n, avisos.length ? `\n  ${avisos.join("\n  ")}` : "bien");
  const largo = ruta === "panel" ? alto : Math.max(alto, await ev("document.documentElement.scrollHeight"));
  const foto = await cdp("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width: ancho, height: largo, scale: 1 } });
  writeFileSync(join(carpeta, `${n}.png`), Buffer.from(foto.result.data, "base64"));
}
// ---------- Lo que manda cada botón ----------
const sw = (n) => `document.querySelector('[role=switch][aria-label="${n}"]').click()`, et = (n) => `document.querySelector('[aria-label^="${n}"]').click()`;
const jugando = estado({ vivo: { ...kcd, belt: belt("running", 4) } });
const elige = (n, t) => `(async () => { document.querySelector('.combo-boton[aria-label="${n}"]').click(); await new Promise((r) => setTimeout(r, 100)); [...document.querySelectorAll("[role=option]")].find((x) => x.textContent === "${t}").click(); })()`;
const ORDENES = [
  ["pausa", "", jugando, clic("Pausa"), "pausa", (a) => a.on === true],
  ["seguir", "", estado({ vivo: { ...kcd }, motor: { paused: true } }), clic("Seguir"), "pausa", (a) => a.on === false],
  ["panel", "", jugando, et("Panel"), "panel", (a) => a.on === true],
  ["sin cinta no hay pausa", "", estado({ vivo: { ...kcd, belt: null }, motor: { paused: true } }), `if ([...document.querySelectorAll("button")].some((b) => /Pausa|Seguir/.test(b.textContent + b.ariaLabel))) throw new Error("hay botón")`, null],
  ["simular", "mando", estado(), clic("Una simulada"), "simula", (a) => a.on === true],
  ["arrancar la simulada", "mando", estado({ sim: true }), et("Arrancar"), "boton_sim", (a) => a.cual === "arrancar"],
  ["cámara", "ajustes", estado(), sw("Usar la cámara de la cinta"), "guarda_config", (a) => a.config.camera === false && a.config.run === 8],
  ["a tope, en proporción", "ajustes", estado(), et("Menos: A tope"), "guarda_config", (a) => a.config.run === 7.9 && a.config.trotAt === 3.12 && a.config.games.rdr2.trotAt === 3.12],
  ["botón de parar", "ajustes", estado(), `${clic("Botones")}; setTimeout(() => ${elige("Parar", "View")}, 100)`, "guarda_config", (a) => a.config.buttons.pause === "View" && a.config.buttons.run === "L3"],
  ["trotar en los demás", "juegos", estado(), `${clic("Los demás")}; setTimeout(() => ${et("Más: Trotar")}, 100)`, "guarda_config", (a) => a.config.trotAt === 3.25 && !a.config.games.kcd2],
  ["trotar en un juego", "juegos", jugando, et("Más: Trotar"), "guarda_config", (a) => a.config.trotAt === 3.15 && a.config.games.kcd2.trotAt === 3.25],
  ["cuestas en un juego", "juegos", jugando, et("Más: Intensidad"), "guarda_config", (a) => a.config.games.kcd2.tilt.part === 0.38 && a.config.tilt.part === 0.33],
  ["restaurar", "juegos", estado({ vivo: { abierto: "rdr2", activo: true } }), clic("Restaurar"), "guarda_config", (a) => !a.config.games.rdr2 && a.config.defaults.ds2],
  ["hacer predeterminado", "juegos", estado({ vivo: { abierto: "rdr2", activo: true } }), clic("Convertir"), "guarda_config", (a) => !a.config.games.rdr2 && a.config.defaults.rdr2.sprint === "A"],
  ["de fábrica", "juegos", estado({ vivo: { abierto: "ds2", activo: true } }), clic("Volver a los"), "guarda_config", (a) => !a.config.defaults.ds2],
];
if (!filtro) for (const [n, ruta, e, pulsa, orden, vale] of ORDENES) {
  await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: guion });
  guion = await pon("piscina", { ...BASE, estado: e });
  await cdp("Page.navigate", { url: "about:blank" });
  await cdp("Page.navigate", { url: `${raiz}#${ruta}` });
  await espera(900);
  await ev(pulsa);
  await espera(400);
  if ((await cdp("Runtime.evaluate", { expression: orden ? "0" : pulsa })).result.exceptionDetails) fallos.push("el botón no debería estar");
  const l = (await ev("window.ordenes")) ?? [];
  const bien = !fallos.splice(0).length && (orden ? l.length === 1 && l[0][0] === orden && vale(l[0][1]) : !l.length);
  if (!bien) mal++;
  console.log(`orden «${n}»`, bien ? "bien" : `MAL: ${JSON.stringify(l).slice(0, 400)}`);
}
console.log(mal ? `${mal} avisos` : "Todo bien");
chrome.kill();
process.exit(mal ? 1 : 0);
