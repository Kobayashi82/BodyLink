import { type PointerEvent, useEffect, useLayoutEffect, useRef, useState } from "react";
import { type Estado, invoke, type JuegoConocido, montado, num, type Punto, type Sesion, useEstado } from "./api";

/** Lo que se ve desde la cinta, a un par de metros: pocas cosas y grandes. */
export default function Panel() {
  const e = useEstado(250);
  const [s, setS] = useState<Sesion>();
  const [juegos, setJuegos] = useState<JuegoConocido[]>([]);
  const [raton, setRaton] = useState(false);
  const [seguro, setSeguro] = useState(false);
  const cierra = () => void invoke("panel", { on: false });
  useEffect(() => {
    document.title = "BodyLink: panel";
    document.body.classList.add("en-panel");
    const lee = () => void invoke<Sesion>("sesion").then(setS, () => {});
    lee();
    void invoke<JuegoConocido[]>("juegos").then((l) => setJuegos(l ?? []), () => {});
    const t = setInterval(lee, 1000);
    const tecla = (x: KeyboardEvent) => x.key === "Escape" && cierra();
    addEventListener("keydown", tecla);
    let w: WakeLockSentinel | undefined;
    navigator.wakeLock?.request("screen").then((x) => (w = x), () => {});
    return () => (clearInterval(t), removeEventListener("keydown", tecla), void w?.release());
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
  if (!e || !s) return null;
  const b = e.vivo.belt;
  const g = e.vivo.game;
  const marcha = b?.phase === "running";
  const va = marcha ? e.motor.real : b?.speed ?? 0;
  const x = estado(e);
  const j = juegos.find((y) => y.id === e.vivo.abierto);
  return (
    <div className={`panel ${raton ? "" : "sin-raton"}`}>
      <section className={`p-estado ${x.clase}`} role="status"><strong>{x.titulo}</strong><span>{x.texto}</span>{j && <em>{j.name}</em>}</section>
      <section className="p-cifra p-vel"><h2>Velocidad</h2><p><b>{num(va)}</b> km/h</p><span>{marcha && Math.abs(e.motor.target - va) > 0.15 ? `${e.motor.target > va ? "Subiendo" : "Bajando"} a ${num(e.motor.target)}` : " "}</span></section>
      <section className="p-cifra p-inc"><h2>Inclinación</h2><p><b>{num(b?.incline ?? 0, 0)}</b> %</p><span>{g ? `En el juego, ${num(g.slope, 0)} %` : " "}</span></section>
      <section className="p-cifra"><h2>Recorrido</h2><p><b>{num(s.total.meters / 1000, 2)}</b> km</p><span>{s.total.climbed >= 1 ? `${num(s.total.climbed, 0)} m de subida` : " "}</span></section>
      <section className="p-cifra"><h2>Tiempo en la cinta</h2><p><b className={s.total.seconds >= 3600 ? "largo" : undefined}>{reloj(s.total.seconds)}</b></p><span>{s.total.seconds > 30 ? `${num(s.total.meters / s.total.seconds * 3.6)} km/h de media` : " "}</span></section>
      <section className="p-graficas">
        <Grafica puntos={s.points} campo="speed" titulo="Velocidad" unidad="km/h" minimo={4} paso={2} d={1} />
        <Grafica puntos={s.points} campo="incline" titulo="Inclinación" unidad="%" minimo={6} paso={3} d={0} tiempos />
      </section>
      <section className="p-juego">
        <h2>{j?.who ?? "El personaje"}</h2>
        {g ? (
          <>
            <p className="p-henry"><b>{num(g.speed, 0)}</b> km/h</p>
            {g.stamina !== null && (
              <div className={`p-aguante ${e.motor.tired ? "agotado" : ""}`}>
                <div><span>Aguante</span><b>{num(g.stamina * 100, 0)} %</b></div>
                <div className="p-barra" role="meter" aria-label="Aguante" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(g.stamina * 100)}><i style={{ width: `${g.stamina * 100}%` }} /></div>
              </div>
            )}
          </>
        ) : <p className="p-nada">{e.vivo.abierto ? "En un menú, o sin el mod." : "No hay ningún juego abierto."}</p>}
        <div className="p-botones">
          <button className="go b" onClick={() => (seguro ? (void invoke("sesion_nueva"), setSeguro(false)) : setSeguro(true))}>{seguro ? "¿Poner todo a cero?" : "Empezar de cero"}</button>
          <button className="go" onClick={cierra}>Cerrar</button>
        </div>
        <dl><div><dt>Máxima tuya</dt><dd>{num(s.total.top)} km/h</dd></div></dl>
      </section>
    </div>
  );
}

const reloj = (s: number) => {
  const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, x = Math.floor(s) % 60, d = (n: number) => String(n).padStart(2, "0");
  return h ? `${h}:${d(m)}:${d(x)}` : `${m}:${d(x)}`;
};

/** Qué está pasando entre la cinta y el juego, en dos palabras, y qué se puede hacer. */
function estado(e: Estado): { titulo: string; texto: string; clase: string } {
  const { motor: m, vivo: v, enlace: k } = e;
  const b = v.belt, g = v.game;
  if (!b) return { titulo: "Sin cinta", texto: k.kfitness || e.sim ? "Enciéndela: K-Fitness no la ve." : "Abre K-Fitness.", clase: "mal" };
  if (b.phase === "fault") return { titulo: "Falta la llave", texto: "Pon la llave de seguridad.", clase: "mal" };
  if (b.phase === "countdown") return { titulo: "Preparado", texto: "La cinta arranca ya.", clase: "aviso" };
  if (b.phase === "stopping") return { titulo: "Frenando", texto: "No te bajes hasta que se pare.", clase: "aviso" };
  if (m.paused) return { titulo: "En pausa", texto: "Toca el botón central para volver.", clase: "quieto" };
  const suelto = g?.combat ? "En combate" : g?.dialog ? "En un diálogo" : g?.mounted ? montado(e.vivo.abierto) : "Mando normal";
  if (b.phase !== "running") return { titulo: m.free && !m.hands ? suelto : "Cinta parada", texto: m.free ? "El mando va normal." : "Mantén el stick adelante para arrancar.", clase: "quieto" };
  if (m.hands) return { titulo: "Manos libres", texto: "El Asistente vuelve a la cinta.", clase: "libre" };
  if (m.free) return { titulo: suelto, texto: "Mando normal, cinta al mínimo.", clase: "libre" };
  if (m.tired) return { titulo: "Sin aguante", texto: "Trota hasta que se recupere.", clase: "aviso" };
  if (m.fleeing) return { titulo: "Huyendo", texto: "Botón central para plantarte y pelear.", clase: "corre" };
  if (m.standing) return m.real > 1.1 ? { titulo: "Parándose", texto: "La cinta baja al mínimo.", clase: "quieto" } : { titulo: "Quieto", texto: "Stick adelante para andar.", clase: "quieto" };
  if (m.sprinting) return { titulo: "Esprintando", texto: g?.stamina !== null && g && g.stamina < 0.25 ? "Queda poco aguante." : "A tope.", clase: "corre" };
  if (v.virtualPad.ly > 30000) return { titulo: "Trotando", texto: m.locked ? "Recuperado: L3 para esprintar." : "", clase: "anda" };
  return { titulo: "Andando", texto: "", clase: "anda" };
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
