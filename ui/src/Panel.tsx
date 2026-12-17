import { type PointerEvent, useEffect, useLayoutEffect, useRef, useState } from "react";
import { type Config, invoke, type JuegoConocido, num, type Punto, type Sesion, useEstado } from "./api";
import Figura from "./Figura";
import { Icono } from "./Iconos";
import Ritmos from "./Ritmos";
import { reloj, situacion } from "./situacion";

/** Lo que se ve desde la cinta, a un par de metros: lo que pasa ahora, muy grande, y la sesión. */
export default function Panel() {
  const e = useEstado(250);
  const [s, setS] = useState<Sesion>();
  const [juegos, setJuegos] = useState<JuegoConocido[]>([]);
  const [c, setC] = useState<Config>();
  const [raton, setRaton] = useState(false);
  const [seguro, setSeguro] = useState(false);
  const cierra = () => void invoke("panel", { on: false });
  useEffect(() => {
    document.title = "BodyLink: panel";
    document.body.classList.add("en-panel");
    const lee = () => void invoke<Sesion>("sesion").then(setS, () => {});
    // Los ajustes se pueden cambiar en la otra ventana con el panel abierto.
    const ajustes = () => (void invoke<JuegoConocido[]>("juegos").then((l) => setJuegos(l ?? []), () => {}), void invoke<Config>("config").then(setC, () => {}));
    lee();
    ajustes();
    const t = setInterval(lee, 1000), u = setInterval(ajustes, 5000);
    const tecla = (x: KeyboardEvent) => x.key === "Escape" && cierra();
    addEventListener("keydown", tecla);
    let w: WakeLockSentinel | undefined;
    navigator.wakeLock?.request("screen").then((x) => (w = x), () => {});
    return () => (clearInterval(t), clearInterval(u), removeEventListener("keydown", tecla), void w?.release());
  }, []);
  // Los botones, solo al mover el ratón.
  useEffect(() => {
    let t = 0, sitio = "";
    const fuera = () => (clearTimeout(t), setRaton(false), setSeguro(false));
    const mueve = (x: globalThis.PointerEvent) => {
      // Con el ratón quieto encima, al redibujarse el panel también llega este aviso: solo cuenta si ha cambiado de sitio.
      const aqui = `${x.screenX},${x.screenY}`;
      if (aqui === sitio) return;
      const primera = !sitio;
      sitio = aqui;
      if (primera) return;
      setRaton(true);
      clearTimeout(t);
      t = window.setTimeout(fuera, 3000);
    };
    addEventListener("pointermove", mueve);
    document.documentElement.addEventListener("pointerleave", fuera);
    return () => (removeEventListener("pointermove", mueve), document.documentElement.removeEventListener("pointerleave", fuera), clearTimeout(t));
  }, []);
  if (!e || !s || !c) return null;
  const b = e.vivo.belt, g = e.vivo.game;
  const marcha = b?.phase === "running";
  const va = marcha ? e.motor.real : b?.speed ?? 0;
  const x = situacion(e);
  const j = juegos.find((y) => y.id === (e.vivo.abierto ?? ""));
  const cuesta = b?.incline ?? 0;
  const cambia = marcha && Math.abs(e.motor.target - va) > 0.15;
  // La cámara se enciende al andar: parado no hay nada que decir.
  const ve = c.camera && !e.sim && marcha ? (e.motor.seen === null ? ["duda", "Buscándote"] : e.motor.seen ? ["si", "Te veo"] : ["no", "No te veo"]) : undefined;
  return (
    <div className={`panel ${raton ? "" : "sin-raton"}`}>
      <section className={`p-ahora e-${x.clase}`}>
        <small>{e.vivo.abierto ? j?.name : e.sim ? "Cinta simulada" : "BodyLink"} · {new Date().toLocaleTimeString("es", { hour: "2-digit", minute: "2-digit" })}</small>
        <strong role="status">{x.titulo}</strong>
        <p className="p-pista">{x.texto || (cambia ? `${e.motor.target > va ? "Subiendo" : "Bajando"} a ${num(e.motor.target)} km/h` : "")}</p>
        {b && <p className="p-va"><b className="num">{num(va)}</b> km/h</p>}
        {b && <Ritmos c={c} t={j?.tuning ?? c} va={marcha ? va : undefined} />}
        {ve && <p className={`p-camara v-${ve[0]}`} role="status"><Icono ico="camara" />{ve[1]}</p>}
        <Figura id={va >= 7 ? "correr" : "cinta"} vel={marcha ? va : 0} cuesta={cuesta} grande />
      </section>
      <section className="p-cuesta">
        <h2>Inclinación</h2>
        <p><b className="num">{num(cuesta, 0)}</b> %</p>
        <span>{g ? (g.slope > -0.5 ? `En el juego, ${num(Math.max(0, g.slope), 0)} %` : `En el juego, bajada del ${num(-g.slope, 0)} %`) : ""}</span>
        {/* La cuña sube con la cinta: al 15 %, lo más que da, del todo. */}
        <svg viewBox="0 0 100 60" preserveAspectRatio="none" aria-hidden><path d={`M0 60L100 ${60 - Math.min(15, cuesta) * 3.5}V60Z`} /></svg>
      </section>
      <section className="p-quien">
        <h2>{j?.id ? j.who : "El personaje"}</h2>
        {g ? <>
          <p><b className="num">{num(g.speed, 0)}</b> km/h</p>
          {g.stamina !== null && (
            <div className={`p-aguante ${e.motor.tired ? "agotado" : ""}`}>
              <div><span>Aguante</span><b>{num(g.stamina * 100, 0)} %</b></div>
              <div className="p-barra" role="meter" aria-label="Aguante" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(g.stamina * 100)}><i style={{ width: `${g.stamina * 100}%` }} /></div>
            </div>
          )}
        </> : <span className="p-nada">{e.vivo.abierto ? "Esperando a la partida." : "Sin juego."}</span>}
      </section>
      <section className="p-sesion">
        <div><h2>Recorrido</h2><p><b className="num">{num(s.total.meters / 1000, 2)}</b> km</p></div>
        <div><h2>Tiempo</h2><p><b className="num">{reloj(s.total.seconds)}</b></p></div>
        <dl>
          <div><dt>Media</dt><dd>{s.total.seconds > 30 ? `${num((s.total.meters / s.total.seconds) * 3.6)} km/h` : "—"}</dd></div>
          <div><dt>Máxima</dt><dd>{s.total.top ? `${num(s.total.top)} km/h` : "—"}</dd></div>
          <div><dt>Subida</dt><dd>{num(s.total.climbed, 0)} m</dd></div>
        </dl>
      </section>
      <section className="p-graficas">
        <Grafica puntos={s.points} campo="speed" titulo="Velocidad" unidad="km/h" minimo={4} paso={2} d={1} />
        <Grafica puntos={s.points} campo="incline" titulo="Inclinación" unidad="%" minimo={6} paso={3} d={0} tiempos />
      </section>
      <div className="p-botones">
        <button className="go b" onClick={() => (seguro ? (void invoke("sesion_nueva"), setSeguro(false)) : setSeguro(true))}>{seguro ? "¿Poner la sesión a cero?" : "Empezar de cero"}</button>
        <button className="go" onClick={cierra}>Cerrar</button>
      </div>
    </div>
  );
}

/** Una medida a lo largo del tiempo en la cinta. Cada una en la suya: son escalas distintas. */
function Grafica({ puntos, campo, titulo, unidad, minimo, paso, d, tiempos }: { puntos: Punto[]; campo: "speed" | "incline"; titulo: string; unidad: string; minimo: number; paso: number; d: number; tiempos?: boolean }) {
  const caja = useRef<HTMLDivElement>(null);
  const [[w, h], setT] = useState([0, 0]);
  const [i, setI] = useState<number>();
  useLayoutEffect(() => {
    const o = new ResizeObserver(([x]) => setT([x.contentRect.width, x.contentRect.height]));
    o.observe(caja.current!);
    return () => o.disconnect();
  }, []);
  // En proporción a la pantalla, como las letras (--u en panel.css).
  const un = Math.min(innerWidth / 100, innerHeight * 0.017778);
  const L = un * 2.7, R = un * 5, A = un * 0.7, B = tiempos ? un * 2 : un * 0.6;
  const fin = puntos.at(-1)?.t ?? 0;
  // Al menos cinco minutos de ancho: los primeros segundos no llenan la gráfica de golpe.
  const ancho = Math.max(300, fin);
  const alto = Math.max(minimo, Math.ceil(Math.max(0, ...puntos.map((p) => p[campo])) / paso) * paso);
  const x = (t: number) => L + (t / ancho) * (w - L - R);
  const y = (v: number) => h - B - (v / alto) * (h - A - B);
  const linea = puntos.map((p, n) => `${n ? "L" : "M"}${x(p.t).toFixed(1)} ${y(p[campo]).toFixed(1)}`).join("");
  const cada = [60, 120, 300, 600, 900, 1800, 3600].find((c) => ancho / c <= 7) ?? 7200;
  const marcas = Array.from({ length: Math.floor(ancho / cada) + 1 }, (_, n) => n * cada);
  const mira = (ev: PointerEvent) => {
    if (!puntos.length) return;
    const t = ((ev.clientX - caja.current!.getBoundingClientRect().left - L) / (w - L - R)) * ancho;
    let c = 0;
    puntos.forEach((p, n) => Math.abs(p.t - t) < Math.abs(puntos[c].t - t) && (c = n));
    setI(c);
  };
  const u = puntos.at(-1), q = i === undefined ? undefined : puntos[Math.min(i, puntos.length - 1)];
  return (
    <figure className={`p-grafica ${campo}`}>
      <figcaption>{titulo} <small>{unidad}</small></figcaption>
      <div ref={caja} onPointerMove={mira} onPointerLeave={() => setI(undefined)}>
        {w > 0 && (
          <svg width={w} height={h} role="img" aria-label={u ? `${titulo}: ahora ${num(u[campo], d)} ${unidad}; máximo ${num(Math.max(...puntos.map((p) => p[campo])), d)}` : `${titulo}: sin datos todavía`}>
            {Array.from({ length: Math.round(alto / paso) + 1 }, (_, n) => n * paso).map((v) => <g key={v}><line className="rej" x1={L} x2={w - R} y1={y(v)} y2={y(v)} /><text x={L - un * 0.6} y={y(v)} dy=".35em" textAnchor="end">{v}</text></g>)}
            {tiempos && marcas.map((t) => <text key={t} x={x(t)} y={h - un * 0.4} textAnchor="middle">{t >= 3600 ? reloj(t).slice(0, -3) + " h" : `${t / 60} min`}</text>)}
            {puntos.length > 1 && <><path className="area" d={`${linea}L${x(u!.t)} ${y(0)}L${x(puntos[0].t)} ${y(0)}Z`} /><path className="curva" d={linea} /></>}
            {u && <><circle className="punta" cx={x(u.t)} cy={y(u[campo])} r={un * 0.36} /><text className="valor" x={x(u.t) + un * 0.8} y={y(u[campo])} dy=".35em">{num(u[campo], d)}</text></>}
            {q && <><line className="cruz" x1={x(q.t)} x2={x(q.t)} y1={A} y2={h - B} /><circle className="punta" cx={x(q.t)} cy={y(q[campo])} r={6} /></>}
          </svg>
        )}
        {q && <p className="p-globo" style={{ left: Math.min(x(q.t) + 14, w - 190), top: A }}><b>{num(q[campo], 1)} {unidad}</b> a los {reloj(q.t)}</p>}
        {!puntos.length && !tiempos && <p className="p-vacia">Aparecerá al empezar a andar.</p>}
      </div>
    </figure>
  );
}
