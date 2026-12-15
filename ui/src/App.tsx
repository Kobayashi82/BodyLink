import { type ReactNode, useEffect, useState } from "react";
import { Elegir } from "./Combo";
import Mando from "./Mando";
import { type Config, type Estado, FASES, invoke, NOMBRES, num, type Oculto, useEstado } from "./api";

type Vista = "estado" | "probar" | "mando" | "cinta";
const VISTAS: [Vista, string][] = [["estado", "Estado"], ["probar", "Probar"], ["mando", "Mando"], ["cinta", "Cinta"]];

export default function App() {
  const [vista, setVista] = useState<Vista>("estado");
  // En Probar se mira el mando moviéndose: más a menudo.
  const e = useEstado(vista === "probar" ? 50 : 250);
  return (
    <>
      <header>
        <strong>BodyLink</strong>
        <nav>{VISTAS.map(([v, t]) => <button key={v} aria-current={v === vista ? "page" : undefined} onClick={() => setVista(v)}>{t}</button>)}</nav>
        {e && <Pausa e={e} />}
      </header>
      <main>
        {!e ? null : vista === "estado" ? <Resumen e={e} ir={setVista} /> : vista === "probar" ? <Probar e={e} /> : <Ajustes vista={vista} />}
      </main>
    </>
  );
}

function Pausa({ e }: { e: Estado }) {
  return (
    <button className={`pausa ${e.motor.paused ? "on" : ""}`} onClick={() => invoke("pausa", { on: !e.motor.paused })} title="Para la cinta y deja el mando tal cual">
      {e.motor.paused ? "En pausa: seguir" : "Pausa"}
    </button>
  );
}

function Luz({ ok, titulo, children }: { ok: boolean | null; titulo: string; children: ReactNode }) {
  return <div className={`luz ${ok === null ? "gris" : ok ? "bien" : "mal"}`}><i /><div><b>{titulo}</b><p>{children}</p></div></div>;
}

/** Qué está conectado y qué está haciendo. */
function Resumen({ e, ir }: { e: Estado; ir: (v: Vista) => void }) {
  const { vivo: v, enlace: k, motor: m } = e;
  const b = v.belt;
  const [o, setO] = useState<Oculto>();
  useEffect(() => void invoke<Oculto>("oculto").then(setO), []);
  return (
    <>
      <h1>Estado</h1>
      <div className="luces">
        <Luz ok={e.sim ? null : k.kfitness} titulo="K-Fitness">{e.sim ? "No hace falta: estás con la cinta simulada." : k.kfitness ? "Conectado al enlace." : "No responde. Ábrelo: es el que tiene la cinta."}</Luz>
        <Luz ok={e.sim ? true : k.cinta} titulo="Cinta">{e.sim ? "La simulada, en Probar." : !k.kfitness ? "Sin K-Fitness no se sabe." : k.cinta ? `${FASES[b?.phase ?? "idle"]}${b ? `, ${num(b.speed)} km/h` : ""}.` : "K-Fitness no la ve: ¿está encendida?"}</Luz>
        <Luz ok={!!v.real} titulo="Mando real">{v.real ? `Conectado: ${v.fuente}.` : "No se ve ninguno. El de Stadia se lee directamente: enciéndelo (botón Stadia)."}</Luz>
        <Luz ok={!v.virtualError} titulo="Mando virtual">{v.virtualError ?? `Listo${v.virtualSlot !== null ? ` (XInput ${v.virtualSlot + 1})` : ""}. Es el que debe usar el juego.`}</Luz>
        {o && <Luz ok={!o.instalado ? null : o.activo && o.permitido && o.mando} titulo="Ocultar el mando real (HidHide)">{!o.instalado ? "Sin instalar. Hace falta para jugar, para que el juego no vea dos mandos. Para probar aquí, no." : !o.activo ? "Instalado, pero apagado: el juego verá los dos mandos." : !o.mando ? "Encendido, pero el mando de Stadia no está en su lista de ocultos." : !o.permitido ? "Falta dar permiso a BodyLink en su lista de programas." : "El juego solo ve el virtual."}</Luz>}
      </div>
      <div className="bloque ahora">
        <div><small>Ahora</small><strong>{m.paused ? "En pausa" : b?.phase === "running" ? (m.mode === "run" ? (m.sprinting ? "Corriendo" : "Acelerando para correr") : "Andando") : "Cinta parada"}</strong></div>
        <div><small>Velocidad pedida</small><strong>{b?.phase === "running" ? `${num(m.target)} km/h` : "—"}</strong></div>
        <div><small>Cinta</small><strong>{b ? `${num(b.speed)} km/h · ${num(b.incline, 0)} %` : "—"}</strong></div>
      </div>
      {v.nota && <p className="nota-viva">{v.nota}</p>}
      {k.error && !e.sim && <p className="error">K-Fitness dice: {k.error}</p>}
      {k.guiada && !e.sim && <p className="nota-viva">Hay una sesión guiada de K-Fitness en marcha: mientras, BodyLink no cambia la velocidad.</p>}
      <p className="soft">Para probar sin juego y sin cinta, <button className="enlace" onClick={() => ir("probar")}>ve a Probar</button> y enciende la cinta simulada.</p>
    </>
  );
}

/** Los dos mandos en directo y la cinta, de verdad o simulada. */
function Probar({ e }: { e: Estado }) {
  const { vivo: v, motor: m } = e;
  const b = v.belt;
  const [msg, setMsg] = useState("");
  const [rate, setRate] = useState<number>();
  useEffect(() => void invoke<Config>("config").then((c) => setRate(c.beltRate)), [m.measuring]);
  return (
    <>
      <h1>Probar</h1>
      <p className="soft">Mueve el mando real: el virtual es lo que verá el juego. El stick izquierdo es el acelerador de la cinta; el del virtual marca lo que va la cinta de verdad.</p>
      <div className="mandos">
        <Mando p={v.real} titulo="Mando real" apagado="No hay ningún mando conectado." />
        <Mando p={v.virtualPad} titulo="Mando virtual (el del juego)" />
      </div>
      <div className="bloque cinta">
        <div className="cab">
          <h2>{e.sim ? "Cinta simulada" : "Cinta de verdad"}</h2>
          <button className="go b" onClick={() => invoke("simula", { on: !e.sim })}>{e.sim ? "Usar la de verdad" : "Usar una simulada"}</button>
        </div>
        <div className="datos">
          <div><small>Estado</small><strong>{b ? FASES[b.phase] : "Sin datos"}</strong></div>
          <div><small>Velocidad</small><strong>{b ? `${num(b.speed)} km/h` : "—"}</strong></div>
          <div><small>Inclinación</small><strong>{b ? `${num(b.incline, 0)} %` : "—"}</strong></div>
          <div><small>Recorrido</small><strong>{b ? `${num(b.meters / 1000, 2)} km` : "—"}</strong></div>
          <div><small>Modo</small><strong>{m.mode === "run" ? (m.sprinting ? "Corriendo" : "Hacia correr") : "Andar"}</strong></div>
        </div>
        <div className="barra"><i style={{ width: `${Math.min(100, ((b?.speed ?? 0) / 12) * 100)}%` }} /></div>
        {e.sim && (
          <div className="fila">
            <span className="soft">Los botones de la cinta simulada:</span>
            <button className="go" onClick={() => invoke("boton_sim", { cual: "arrancar" })}>Arrancar</button>
            <button className="go b" onClick={() => invoke("boton_sim", { cual: "parar" })}>Parar</button>
          </div>
        )}
        <div className="fila">
          <button className="go b" disabled={m.measuring} onClick={() => invoke("mide").then(() => setMsg(""), (x) => setMsg(String(x)))}>{m.measuring ? "Midiendo…" : "Medir la cinta"}</button>
          <span className="soft">Lo que tarda en cambiar de velocidad: {rate ? `${num(rate, 2)} km/h por segundo` : "—"}. Se mide pasando de 3 a 6 km/h.</span>
        </div>
        {msg && <p className="error">{msg}</p>}
        {v.nota && <p className="nota-viva">{v.nota}</p>}
        <p className="soft">Órdenes a la cinta: {v.ordenes.length ? v.ordenes.join(" · ") : "ninguna todavía"}.</p>
      </div>
      <div className="bloque">
        <h2>Cómo probarlo</h2>
        <ol>
          <li>Pulsa «Usar una simulada» y mantén el stick izquierdo adelante casi un segundo: la cinta arranca, con su cuenta atrás. El mando vibra (el de Stadia por Bluetooth, no: Windows no le deja).</li>
          <li>Al moverse, sube sola a la velocidad de andar. Con el stick, adelante sube y atrás baja; al soltarlo, se queda.</li>
          <li>Al pasar de la velocidad de esprintar, el sprint del virtual se enciende solo. Pulsar el stick (L3) salta a la de correr, y otra vez vuelve.</li>
          <li>Atrás hasta el mínimo, y seguir: la cinta se para. Suelta, tira otra vez atrás, y el personaje anda hacia atrás.</li>
          <li>El botón del Asistente (el de Stadia, que ningún juego usa) es la pausa: para la cinta y deja pasar el mando tal cual.</li>
        </ol>
      </div>
    </>
  );
}

const BOTONES = NOMBRES.map((n) => ({ valor: n, texto: n }));

/** Los botones y los límites de la cinta, que pone BodyLink (K-Fitness solo recorta a lo que da la cinta). */
function Ajustes({ vista }: { vista: "mando" | "cinta" }) {
  const [c, setC] = useState<Config>();
  const [msg, setMsg] = useState("");
  useEffect(() => void invoke<Config>("config").then(setC), []);
  if (!c) return null;
  const guarda = (n: Config) => invoke<Config>("guarda_config", { config: n }).then((x) => (setC(x), setMsg("")), (x) => setMsg(String(x)));
  const num1 = (k: keyof Config, nombre: string, de: number, unidad: string, texto: string, d = 1) => (
    <div className="ajuste" key={k}>
      <div><h3>{nombre}</h3><p className="soft">{texto}</p></div>
      <span className="paso">
        <button onClick={() => guarda({ ...c, [k]: Math.round(((c[k] as number) - de) * 100) / 100 })}>−</button>
        <b>{num(c[k] as number, d)} {unidad}</b>
        <button onClick={() => guarda({ ...c, [k]: Math.round(((c[k] as number) + de) * 100) / 100 })}>+</button>
      </span>
    </div>
  );
  const btn = (k: "run" | "pause" | "sprint", nombre: string, texto: string) => (
    <div className="ajuste" key={k}>
      <div><h3>{nombre}</h3><p className="soft">{texto}</p></div>
      <Elegir etiqueta={nombre} valor={c.buttons[k]} opciones={BOTONES} cambia={(x) => guarda({ ...c, buttons: { ...c.buttons, [k]: x } })} />
    </div>
  );
  return (
    <>
      <h1>{vista === "mando" ? "Mando" : "Cinta"}</h1>
      {vista === "mando" ? (
        <div className="ajustes">
          {btn("run", "Saltar a correr", "Con la cinta en marcha, la pone a la velocidad de correr; otra vez, vuelve a la de antes. No llega al juego.")}
          {btn("pause", "Pausa", "Para la cinta y deja pasar el mando tal cual (combate, diálogos, inventario). No llega al juego.")}
          {btn("sprint", "Esprintar en el juego", "El botón que pulsa el mando virtual cuando la cinta, de verdad, pasa de la velocidad de esprintar.")}
          <div className="ajuste">
            <div><h3>Cómo esprinta el juego</h3><p className="soft">Hay juegos en que se mantiene pulsado y otros en que se pulsa una vez para empezar y otra para acabar.</p></div>
            <Elegir etiqueta="Cómo esprinta" valor={c.buttons.sprintStyle} opciones={[{ valor: "hold", texto: "Mantener pulsado" }, { valor: "toggle", texto: "Una pulsación" }]} cambia={(x) => guarda({ ...c, buttons: { ...c.buttons, sprintStyle: x as "hold" | "toggle" } })} />
          </div>
          <div className="ajuste">
            <div><h3>Cruceta arriba y abajo</h3><p className="soft">Con la cinta en marcha, sube o baja la velocidad a pasos. Mientras, no llegan al juego.</p></div>
            <button className={`go b ${c.buttons.dpadSpeed ? "si" : ""}`} role="switch" aria-checked={c.buttons.dpadSpeed} onClick={() => guarda({ ...c, buttons: { ...c.buttons, dpadSpeed: !c.buttons.dpadSpeed } })}>{c.buttons.dpadSpeed ? "Sí" : "No"}</button>
          </div>
          <p className="soft">El stick izquierdo es el acelerador: adelante arranca la cinta y sube la velocidad; atrás la baja y, al mínimo, la para. Para parar de golpe, la pausa.</p>
        </div>
      ) : (
        <div className="ajustes">
          {num1("walk", "Andar", 0.1, "km/h", "A la que se pone al arrancar. Después manda el stick, o los botones de la propia cinta.")}
          {num1("run", "Correr", 0.1, "km/h", "A la que salta al pulsar el stick.")}
          {num1("sprintAt", "Esprintar desde", 0.1, "km/h", "El juego esprinta cuando la cinta, de verdad, pasa de aquí.")}
          {num1("maxSpeed", "Velocidad máxima", 0.1, "km/h", "Nunca más rápido, se pida lo que se pida. Si va más rápida, se baja.")}
          {num1("maxIncline", "Inclinación máxima", 1, "%", "Si la cinta pasa de aquí, se baja.", 0)}
          {num1("stickFull", "Stick del todo a", 0.1, "km/h", "A esta velocidad el personaje va a tope; por debajo, en proporción.")}
          {num1("stickMin", "Stick mínimo", 0.05, "", "Lo menos que se inclina con la cinta en marcha (de 0 a 1): por debajo, muchos juegos no se mueven.", 2)}
          {num1("throttle", "Fuerza del acelerador", 0.1, "km/h/s", "Con el stick a fondo, lo que cambia la velocidad cada segundo. La cinta no va más deprisa de lo que da.")}
          {num1("step", "Paso de la cruceta", 0.1, "km/h", "Lo que cambia cada pulsación.")}
          <div className="ajuste"><div><h3>Lo que tarda la cinta</h3><p className="soft">Se mide en Probar, con la cinta en marcha. Sirve para la cinta simulada.</p></div><b>{num(c.beltRate, 2)} km/h por segundo</b></div>
        </div>
      )}
      {msg && <p className="error">{msg}</p>}
    </>
  );
}
