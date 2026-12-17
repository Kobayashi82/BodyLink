import { useEffect, useState } from "react";
import { type Config, type Estado, invoke, type JuegoConocido, montado, num, type Oculto, type Sesion } from "./api";
import { conexiones, loQueFalta } from "./conexiones";
import Figura from "./Figura";
import { Accion, Ayuda, Icono } from "./Iconos";
import type { Vista } from "./Menu";
import Ritmos from "./Ritmos";
import { reloj, situacion } from "./situacion";

type Ver = (v: Vista) => void;

/** Qué pasa ahora, si está todo conectado y cómo va la sesión. */
export default function Inicio({ e, ver }: { e: Estado; ver: Ver }) {
  const { vivo: v, enlace: k } = e;
  const [c, setC] = useState<Config>();
  const [l, setL] = useState<JuegoConocido[]>([]);
  const [s, setS] = useState<Sesion>();
  const [o, setO] = useState<Oculto>();
  useEffect(() => {
    const lee = () => void invoke<Sesion>("sesion").then(setS, () => {});
    // HidHide se cambia fuera: al volver a la ventana se mira otra vez.
    const mira = () => void invoke<Oculto>("oculto").then(setO, () => {});
    void invoke<Config>("config").then(setC, () => {});
    void invoke<JuegoConocido[]>("juegos").then(setL, () => {});
    lee();
    mira();
    const t = setInterval(lee, 2000);
    addEventListener("focus", mira);
    return () => (clearInterval(t), removeEventListener("focus", mira));
  }, []);
  if (!c) return null;
  const cosas = conexiones(e, o, c.camera);
  const falta = loQueFalta(cosas), cuantas = cosas.filter((x) => x.pide).length;
  const j = l.find((x) => x.id === v.abierto);
  const marcha = v.belt?.phase === "running";
  const va = v.activo ? e.motor.real : v.belt?.speed ?? 0;
  const avisos = [
    v.nota,
    k.guiada && !e.sim && "Hay una sesión guiada de K-Fitness en marcha: mientras, BodyLink no cambia la velocidad.",
    k.error && !e.sim && v.activo && `K-Fitness dice: ${k.error}`,
  ].filter((x): x is string => !!x);
  return (
    <>
      {avisos.map((x) => <p key={x} className="bloque aviso-vivo" role="status">{x}</p>)}
      <div className="mosaico hoy">
        <Ahora e={e} j={j} falta={falta} ver={ver} />
        <section className="b-conexiones">
          <small>Conexiones</small>
          <strong>{cuantas ? (cuantas === 1 ? "Falta una cosa" : `Faltan ${cuantas} cosas`) : "Todo listo"}</strong>
          <p className="soft">{v.activo ? falta || "Todo lo que hace falta está en su sitio." : falta ? "En naranja, lo que hace falta para jugar." : "Abre un juego cuando quieras."}</p>
          <ul className="conexiones">
            {cosas.map((x) => (
              <li key={x.id} className={`conexion con-ayuda n-${x.nivel}`} tabIndex={0} aria-label={`${x.nombre}: ${x.texto}`}>
                <span className="luz"><Icono ico={x.ico} />{(x.nivel === "aviso" || x.nivel === "mal") && <em aria-hidden>!</em>}</span>
                <small aria-hidden>{x.nombre}</small>
                <Ayuda titulo={x.nombre} texto={x.texto} />
              </li>
            ))}
          </ul>
        </section>
      </div>
      <div className="mosaico abajo">
        <button className="b-ritmos" onClick={() => ver("juegos")}>
          <small>{j ? `Los ritmos de ${j.who}` : "Los ritmos, según la cinta"}</small>
          <strong>A tope, a {num(c.run)} km/h</strong>
          <Ritmos c={c} t={j?.tuning ?? c} va={marcha ? va : undefined} />
        </button>
        <LaSesion s={s} />
        <ElJuego e={e} j={j} ver={ver} />
      </div>
    </>
  );
}

function Ahora({ e, j, falta, ver }: { e: Estado; j?: JuegoConocido; falta: string; ver: Ver }) {
  const { vivo: v, motor: m } = e;
  const b = v.belt;
  const marcha = b?.phase === "running";
  // Sin juego no se toca la cinta: lo que cuenta es si está todo para empezar.
  const x = v.activo ? situacion(e)
    : m.paused ? { titulo: "En pausa", texto: "El mando pasa tal cual.", clase: "quieto" }
    : falta ? { titulo: "Casi listo", texto: falta, clase: "quieto" }
    : { titulo: "Listo para jugar", texto: "Abre un juego y mantén el stick adelante: la cinta arranca sola.", clase: "anda" };
  const va = marcha ? (v.activo ? m.real : b.speed) : 0;
  const donde = j?.name ?? (e.sim ? "Cinta simulada" : v.activo ? "Otro juego" : marcha ? "Sin juego: no toco la cinta" : "Sin juego");
  return (
    <section className={`b-estado e-${x.clase}`}>
      <small>{donde}</small>
      <strong role="status">{x.titulo}</strong>
      {x.texto && <p>{x.texto}</p>}
      {marcha && <p className="a-cuanto"><b className="num">{num(va)}</b> km/h{b.incline > 0 && <> · <b className="num">{num(b.incline, 0)}</b> %</>}</p>}
      {marcha && v.activo && Math.abs(m.target - va) > 0.15 && <small>{m.target > va ? "Subiendo" : "Bajando"} a {num(m.target)} km/h</small>}
      <span className="fila">
        {v.activo ? <>
          <Accion ico={m.paused ? "seguir" : "parar"} principal titulo={m.paused ? "Seguir" : "Pausa"} texto={m.paused ? "El mando vuelve a llevar la cinta" : "Para la cinta y deja el mando tal cual"} onClick={() => void invoke("pausa", { on: !m.paused })} />
          <Accion ico="panel" titulo="Panel" texto="A pantalla completa, para verlo desde la cinta" onClick={() => void invoke("panel", { on: true })} />
          {e.sim && <Accion ico="probar" titulo="Probar" texto="Los botones de la cinta simulada" onClick={() => ver("probar")} />}
        </> : <Accion ico="probar" principal titulo="Probar" texto="Los mandos en directo y una cinta simulada" onClick={() => ver("probar")} />}
      </span>
      {/* Con el juego delante no se mueve: la gráfica, para él. */}
      <Figura id={va >= 7 ? "correr" : "cinta"} vel={va} cuesta={b?.incline ?? 0} quieto={!!v.abierto && !document.hasFocus()} />
    </section>
  );
}

/** Lo andado desde que se abrió el juego, con la velocidad de fondo. */
function LaSesion({ s }: { s?: Sesion }) {
  const t = s?.total;
  if (!t || t.seconds < 1) return <section className="b-sesion"><small>Esta sesión</small><strong>Sin andar aún</strong><small>Cuenta con la cinta en marcha y un juego abierto.</small></section>;
  const p = s.points, fin = p.at(-1)?.t ?? 1, alto = Math.max(4, ...p.map((x) => x.speed)) * 1.1;
  const linea = p.map((x, i) => `${i ? "L" : "M"}${((x.t / fin) * 100).toFixed(2)} ${(40 - (x.speed / alto) * 40).toFixed(2)}`).join("");
  return (
    <section className="b-sesion">
      <small>Esta sesión</small>
      <strong className="num">{num(t.meters / 1000, 2)}<i> km</i></strong>
      <dl>
        <div><dt>Tiempo</dt><dd>{reloj(t.seconds)}</dd></div>
        <div><dt>Máxima</dt><dd>{num(t.top)} km/h</dd></div>
        {t.climbed >= 1 && <div><dt>Subida</dt><dd>{num(t.climbed, 0)} m</dd></div>}
      </dl>
      {p.length > 2 && <svg viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden><path className="area" d={`${linea}L100 40L${(p[0].t / fin) * 100} 40Z`} /><path className="curva" d={linea} /></svg>}
    </section>
  );
}

/** Lo que cuenta el mod (o la memoria) del juego abierto. */
function ElJuego({ e, j, ver }: { e: Estado; j?: JuegoConocido; ver: Ver }) {
  const g = e.vivo.game;
  if (!g) return (
    <button className="b-juego" onClick={() => ver("juegos")}>
      <small>Juego</small>
      <strong>{j ? "Sin datos" : "Ninguno abierto"}</strong>
      <small>{j ? "Está abierto, pero no cuenta nada: en un menú, o sin el mod." : "Al abrir uno de los conocidos, se ponen sus ajustes."}</small>
    </button>
  );
  return (
    <button className="b-juego" onClick={() => ver("juegos")}>
      <small>{j?.who ?? "El personaje"}{g.dialog ? " · en un diálogo" : g.combat ? " · en combate" : g.mounted ? ` · ${montado(e.vivo.abierto).toLowerCase()}` : ""}</small>
      <strong className="num">{num(g.speed, 0)}<i> km/h</i></strong>
      <small>{g.slope >= 0.5 ? `Cuesta arriba del ${num(g.slope, 0)} %` : g.slope <= -0.5 ? `Cuesta abajo del ${num(-g.slope, 0)} %` : "En llano"}</small>
      {g.stamina !== null && (
        <span className="aguante"><small>Aguante</small><b>{num(g.stamina * 100, 0)} %</b>
          <span className="avance" role="meter" aria-label="Aguante" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(g.stamina * 100)}><i style={{ width: `${g.stamina * 100}%` }} /></span></span>
      )}
    </button>
  );
}
