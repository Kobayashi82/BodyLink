import { type ReactNode, useEffect, useState } from "react";
import { Elegir } from "./Combo";
import Mando from "./Mando";
import { type Config, type Estado, FASES, invoke, montado, NOMBRES, num, type JuegoConocido, type Oculto, type Tuning, useEstado } from "./api";

type Vista = "estado" | "probar" | "mando" | "cinta" | "juegos" | "ajustes";
const VISTAS: [Vista, string][] = [["estado", "Estado"], ["probar", "Probar"], ["mando", "Mando"], ["cinta", "Cinta"], ["juegos", "Juegos"], ["ajustes", "Ajustes"]];

export default function App() {
  const [vista, setVista] = useState<Vista>("estado");
  // En Probar se mira el mando moviéndose: más a menudo.
  const e = useEstado(vista === "probar" ? 50 : 250);
  return (
    <>
      <header>
        <strong>BodyLink</strong>
        <nav>{VISTAS.map(([v, t]) => <button key={v} aria-current={v === vista ? "page" : undefined} onClick={() => setVista(v)}>{t}</button>)}</nav>
        <button className="go b" disabled={!e?.vivo.activo} onClick={() => invoke("panel", { on: true })} title={e?.vivo.activo ? "A pantalla completa, para verlo desde la cinta" : "Se puede abrir con un juego abierto"}>Panel</button>
        {e && <Pausa e={e} />}
      </header>
      <main>
        {!e ? null : vista === "estado" ? <Resumen e={e} ir={setVista} /> : vista === "probar" ? <Probar e={e} /> : vista === "juegos" ? <Juegos abierto={e.vivo.abierto} /> : <Ajustes vista={vista} />}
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
        {!e.sim && k.kfitness && b?.phase === "running" && <Luz ok={m.seen ?? null} titulo="Cámara de la cinta">{m.seen == null ? "No hay, o aún no sabe si andas." : m.seen ? "Te ve andar." : "No te ve andar en la cinta."}</Luz>}
        <Luz ok={!!v.real} titulo="Mando real">{v.real ? `Conectado: ${v.fuente}.` : "No se ve ninguno. El de Stadia se lee directamente: enciéndelo (botón Stadia)."}</Luz>
        <Luz ok={!v.virtualError} titulo="Mando virtual">{v.virtualError ?? `Listo${v.virtualSlot !== null ? ` (XInput ${v.virtualSlot + 1})` : ""}. Es el que debe usar el juego.`}</Luz>
        {o && <Luz ok={!o.instalado ? null : o.activo && o.permitido && o.mando} titulo="Ocultar el mando real (HidHide)">{!o.instalado ? "Sin instalar. Hace falta para jugar, para que el juego no vea dos mandos. Para probar aquí, no." : !o.activo ? "Instalado, pero apagado: el juego verá los dos mandos." : !o.mando ? "Encendido, pero el mando de Stadia no está en su lista de ocultos." : !o.permitido ? "Falta dar permiso a BodyLink en su lista de programas." : "El juego solo ve el virtual."}</Luz>}
        <Juego e={e} />
      </div>
      <div className="bloque ahora">
        <div><small>Ahora</small><strong>{m.paused ? "En pausa" : !v.activo ? "Sin juego: no toco la cinta" : m.tired ? "Sin aguante: a trotar" : m.hands ? "Manos libres" : m.free ? "Mando normal" : b?.phase === "running" ? m.standing ? "Quieto, con la cinta al mínimo" : (m.mode === "run" ? (m.sprinting ? "Corriendo" : "Acelerando para correr") : "Andando") : "Cinta parada"}</strong></div>
        <div><small>Velocidad pedida</small><strong>{b?.phase === "running" ? `${num(m.target)} km/h` : "—"}</strong></div>
        <div><small>Cinta</small><strong>{b ? `${num(b.phase === "running" ? m.real : b.speed)} km/h · ${num(b.incline, 0)} %` : "—"}</strong></div>
      </div>
      {v.nota && <p className="nota-viva">{v.nota}</p>}
      {k.error && !e.sim && <p className="error">K-Fitness dice: {k.error}</p>}
      {k.guiada && !e.sim && <p className="nota-viva">Hay una sesión guiada de K-Fitness en marcha: mientras, BodyLink no cambia la velocidad.</p>}
      <p className="soft">Para probar sin juego y sin cinta, <button className="enlace" onClick={() => ir("probar")}>ve a Probar</button> y enciende la cinta simulada.</p>
    </>
  );
}

/** Lo que cuenta el mod del juego. */
function Juego({ e }: { e: Estado }) {
  const g = e.vivo.game;
  const [l, setL] = useState<JuegoConocido[]>([]);
  useEffect(() => void invoke<JuegoConocido[]>("juegos").then(setL), []);
  const nombre = l.find((x) => x.id === e.vivo.abierto)?.name;
  return <Luz ok={g ? true : null} titulo={nombre ?? "Ningún juego abierto"}>{!g ? (nombre ? "Abierto, pero no cuenta nada: está en un menú, o sin el mod." : "Se reconocen los de la pestaña Juegos; con los demás, se usan los ajustes generales.") : `${g.dialog ? "En un diálogo" : g.combat ? "En combate" : g.mounted ? montado(e.vivo.abierto) : "Andando por ahí"}, a ${num(g.speed)} km/h, con una cuesta del ${num(g.slope, 0)} %${g.stamina !== null ? ` y el ${num(g.stamina * 100, 0)} % de aguante` : ""}.${e.motor.fleeing ? " Sigues corriendo: toca el botón de parar para pelear." : ""}`}</Luz>;
}

/** Los dos mandos en directo y la cinta, de verdad o simulada. */
function Probar({ e }: { e: Estado }) {
  const { vivo: v, motor: m } = e;
  const b = v.belt;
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
            <button className="go b" aria-label="Más rápido, con el botón de la cinta" onClick={() => invoke("boton_sim", { cual: "mas" })}>+</button>
            <button className="go b" aria-label="Más despacio, con el botón de la cinta" onClick={() => invoke("boton_sim", { cual: "menos" })}>−</button>
          </div>
        )}
        {v.nota && <p className="nota-viva">{v.nota}</p>}
        <p className="soft">Órdenes a la cinta: {v.ordenes.length ? v.ordenes.join(" · ") : "ninguna todavía"}.</p>
      </div>
      <div className="bloque">
        <h2>Cómo probarlo</h2>
        <ol>
          <li>Pulsa «Usar una simulada» y mantén el stick izquierdo adelante casi un segundo: la cinta arranca, con su cuenta atrás. El mando vibra (el de Stadia por Bluetooth, no: Windows no le deja).</li>
          <li>Se queda al mínimo, con el personaje quieto. Con el stick, adelante anda y sube, y atrás baja; al soltarlo, se queda.</li>
          <li>Al pasar de la velocidad de esprintar, el sprint del virtual se enciende solo. Pulsar el stick (L3) salta a la de correr, y otra vez vuelve.</li>
          <li>Atrás hasta el mínimo: el personaje se para y la cinta sigue, despacio. Suelta, tira otra vez atrás, y anda hacia atrás.</li>
          <li>El botón central de Stadia: un toque, el personaje quieto y la cinta al mínimo. Mantenido, la cinta se para y el mando pasa tal cual; otro toque, y vuelve.</li>
        </ol>
      </div>
    </>
  );
}

function Interruptor({ nombre, texto, on, cambia }: { nombre: string; texto: string; on: boolean; cambia: () => void }) {
  return (
    <div className="ajuste">
      <div><h3>{nombre}</h3><p className="soft">{texto}</p></div>
      <button className={`go b ${on ? "si" : ""}`} role="switch" aria-checked={on} aria-label={nombre} onClick={cambia}>{on ? "Sí" : "No"}</button>
    </div>
  );
}

function PantallaPanel({ valor, cambia }: { valor: string; cambia: (x: string) => void }) {
  const [l, setL] = useState<{ id: string; nombre: string }[]>([]);
  useEffect(() => void invoke<{ id: string; nombre: string }[]>("pantallas").then(setL), []);
  return (
    <div className="ajuste">
      <div><h3>Pantalla del panel</h3><p className="soft">Dónde se abre el panel a pantalla completa. Sin elegir, en la que no sea la principal.</p></div>
      <Elegir etiqueta="Pantalla del panel" valor={l.some((x) => x.id === valor) ? valor : ""} opciones={[{ valor: "", texto: "La secundaria" }, ...l.map((x) => ({ valor: x.id, texto: x.nombre }))]} cambia={cambia} />
    </div>
  );
}

function ConWindows() {
  const [on, setOn] = useState<boolean>();
  const [msg, setMsg] = useState("");
  useEffect(() => void invoke<boolean>("con_windows").then(setOn, (x) => setMsg(String(x))), []);
  return (
    <>
      <Interruptor nombre="Iniciar con Windows" texto="Escondido junto al reloj. Ojo: mientras BodyLink está abierto hay un mando virtual conectado, y otros juegos lo verán." on={!!on} cambia={() => invoke<boolean>("pon_con_windows", { on: !on }).then(setOn, (x) => setMsg(String(x)))} />
      {msg && <p className="error">{msg}</p>}
    </>
  );
}

const BOTONES = NOMBRES.map((n) => ({ valor: n, texto: n }));

/** Lo que cambia de un juego a otro. BodyLink ve cuál está abierto y pone lo suyo. */
function Juegos({ abierto }: { abierto: string | null }) {
  const [c, setC] = useState<Config>();
  const [l, setL] = useState<JuegoConocido[]>([]);
  const [cual, setCual] = useState(abierto ?? "");
  const [msg, setMsg] = useState("");
  const lee = () => Promise.all([invoke<Config>("config").then(setC), invoke<JuegoConocido[]>("juegos").then(setL)]);
  useEffect(() => void lee(), []);
  if (!c) return null;
  const j = l.find((x) => x.id === cual);
  const t: Tuning = j?.tuning ?? { trotAt: c.trotAt, sprintAt: c.sprintAt, stickWalk: c.stickWalk, sprint: c.buttons.sprint, sprintStyle: c.buttons.sprintStyle };
  const manda = (n: Config) => invoke("guarda_config", { config: n }).then(() => (setMsg(""), lee()), (x) => setMsg(String(x)));
  const pon = (p: Partial<Tuning>) => {
    const n = { ...t, ...p };
    if (j) return manda({ ...c, games: { ...c.games, [j.id]: n } });
    const { sprint, sprintStyle, ...v } = n;
    return manda({ ...c, ...v, buttons: { ...c.buttons, sprint, sprintStyle } });
  };
  const paso = (k: "trotAt" | "sprintAt" | "stickWalk", nombre: string, de: number, unidad: string, texto: string, d = 1) => (
    <div className="ajuste">
      <div><h3>{nombre}</h3><p className="soft">{texto}</p></div>
      <span className="paso">
        <button aria-label={`Menos: ${nombre}`} onClick={() => pon({ [k]: Math.round((t[k] - de) * 100) / 100 })}>−</button>
        <b>{num(t[k], d)} {unidad}</b>
        <button aria-label={`Más: ${nombre}`} onClick={() => pon({ [k]: Math.round((t[k] + de) * 100) / 100 })}>+</button>
      </span>
    </div>
  );
  const { [cual]: _, ...sin } = c.games;
  return (
    <>
      <h1>Juegos</h1>
      <p className="soft">{abierto ? `Abierto ahora: ${l.find((x) => x.id === abierto)?.name}. Se usan sus ajustes.` : "No hay abierto ninguno de los conocidos: se usan los generales."}</p>
      <div className="ajustes">
        <div className="ajuste">
          <div><h3>Ajustes de</h3><p className="soft">{!j ? "Para cualquier juego que no esté en la lista." : j.own ? "Tiene los suyos propios." : j.id === "kcd2" ? "Usa los generales hasta que cambies algo aquí." : "Sin probar todavía: es un punto de partida."}</p></div>
          <Elegir etiqueta="Juego" valor={cual} opciones={[{ valor: "", texto: "General" }, ...l.map((x) => ({ valor: x.id, texto: x.name }))]} cambia={setCual} />
        </div>
        {paso("trotAt", "Trotar desde", 0.1, "km/h", "Por debajo, el personaje anda; desde aquí, trota.")}
        {paso("sprintAt", "Esprintar desde", 0.1, "km/h", "Desde aquí, el personaje esprinta (y gasta aguante).")}
        {paso("stickWalk", "Stick al andar", 0.05, "", "Lo que se inclina (de 0 a 1) para que ande. En Kingdom Come II, entre 0,35 y 0,7.", 2)}
        <div className="ajuste">
          <div><h3>Botón que pulsa BodyLink para esprintar</h3><p className="soft">Lo pulsa solo al llegar a esa velocidad; tú no tienes que hacer nada. Pon el que use el juego.</p></div>
          <Elegir etiqueta="Botón que pulsa BodyLink para esprintar" valor={t.sprint} opciones={BOTONES} cambia={(x) => pon({ sprint: x })} />
        </div>
        <div className="ajuste">
          <div><h3>Cómo lo pulsa</h3><p className="soft">Según el juego: apretado mientras corres, o una vez para empezar y otra para acabar.</p></div>
          <Elegir etiqueta="Cómo lo pulsa" valor={t.sprintStyle} opciones={[{ valor: "hold", texto: "Mantener pulsado" }, { valor: "toggle", texto: "Una pulsación" }, { valor: "tap", texto: "Mantener para correr, seguido para esprintar" }]} cambia={(x) => pon({ sprintStyle: x as "hold" | "toggle" | "tap" })} />
        </div>
        {j?.own && <button className="go b" onClick={() => manda({ ...c, games: sin })}>Volver a los de inicio</button>}
      </div>
      {msg && <p className="error">{msg}</p>}
    </>
  );
}

/** Los botones y los límites de la cinta, que pone BodyLink (K-Fitness solo recorta a lo que da la cinta). */
function Ajustes({ vista }: { vista: "mando" | "cinta" | "ajustes" }) {
  const [c, setC] = useState<Config>();
  const [msg, setMsg] = useState("");
  useEffect(() => void invoke<Config>("config").then(setC), []);
  if (!c) return null;
  const guarda = (n: Config) => invoke<Config>("guarda_config", { config: n }).then((x) => (setC(x), setMsg("")), (x) => setMsg(String(x)));
  const pon = (k: keyof Config, v: number) => {
    const r = Math.round(v * 100) / 100;
    if (k !== "run") return guarda({ ...c, [k]: r });
    // Al cambiar el tope, andar y trotar se estiran con él, desde el mínimo de la cinta.
    const tope = Math.min(Math.max(r, 2), c.maxSpeed), por = (tope - 0.8) / (c.run - 0.8);
    const escala = (x: number) => Math.round((0.8 + (x - 0.8) * por) * 100) / 100;
    const games = Object.fromEntries(Object.entries(c.games).map(([g, t]) => [g, { ...t, trotAt: escala(t.trotAt), sprintAt: escala(t.sprintAt) }]));
    return guarda({ ...c, run: tope, trotAt: escala(c.trotAt), sprintAt: escala(c.sprintAt), games });
  };
  const num1 = (k: keyof Config, nombre: string, de: number, unidad: string, texto: string, d = 1) => (
    <div className="ajuste" key={k}>
      <div><h3>{nombre}</h3><p className="soft">{texto}</p></div>
      <span className="paso">
        <button onClick={() => pon(k, (c[k] as number) - de)}>−</button>
        <b>{num(c[k] as number, d)} {unidad}</b>
        <button onClick={() => pon(k, (c[k] as number) + de)}>+</button>
      </span>
    </div>
  );
  const sino = (k: "startHidden" | "closeHides" | "hideInGame" | "panelInGame" | "anyGame" | "beep", nombre: string, texto: string) => (
    <Interruptor key={k} nombre={nombre} texto={texto} on={c[k]} cambia={() => guarda({ ...c, [k]: !c[k] })} />
  );
  const btn = (k: "run" | "pause" | "hands", nombre: string, texto: string) => (
    <div className="ajuste" key={k}>
      <div><h3>{nombre}</h3><p className="soft">{texto}</p></div>
      <Elegir etiqueta={nombre} valor={c.buttons[k]} opciones={BOTONES} cambia={(x) => guarda({ ...c, buttons: { ...c.buttons, [k]: x } })} />
    </div>
  );
  return (
    <>
      <h1>{vista === "mando" ? "Mando" : vista === "cinta" ? "Cinta" : "Ajustes"}</h1>
      {vista === "ajustes" ? (
        <div className="ajustes">
          {sino("startHidden", "Empezar escondido", "Al abrirlo, solo el icono junto al reloj, sin ventana.")}
          {sino("closeHides", "Al cerrar la ventana, seguir junto al reloj", "Si no, se cierra del todo y el juego se queda sin mando. Al salir, siempre se para antes la cinta.")}
          {sino("hideInGame", "Esconderse al empezar a jugar", "Cuando se abre uno de los juegos de la pestaña Juegos.")}
          <PantallaPanel valor={c.panelScreen} cambia={(x) => guarda({ ...c, panelScreen: x }).then(() => invoke("mueve_panel"))} />
          {sino("panelInGame", "Abrir el panel al empezar a jugar", "En su pantalla, sin quitarle el sitio al juego. Se cierra solo al cerrar el juego, con Esc o con su botón.")}
          {sino("anyGame", "Llevar la cinta sin un juego conocido", "Para jugar a otros que no están en la pestaña Juegos. Si no, sin juego el mando no mueve la cinta ni se abre el panel.")}
          <ConWindows />
          {sino("beep", "Pitar", "Agudo al entrar en manos libres, grave al volver a la cinta, y tres notas bajando cuando el personaje se queda sin aguante.")}
        </div>
      ) : vista === "mando" ? (
        <div className="ajustes">
          {btn("run", "Saltar a correr", "Con la cinta en marcha, la pone a la velocidad de correr; otra vez, vuelve a la de antes. No llega al juego.")}
          {btn("pause", "Parar", "Un toque: el personaje se para y la cinta va al mínimo. Mantenido: la cinta se para y el mando pasa tal cual. No llega al juego.")}
          {btn("hands", "Manos libres", "Un toque: el stick mueve al personaje y la cinta va al mínimo (coger flores, andar por una casa). Otro, o el de parar: vuelve la cinta. No llega al juego.")}
          <div className="ajuste">
            <div><h3>Cruceta arriba y abajo</h3><p className="soft">Con la cinta en marcha, sube o baja la velocidad a pasos. Mientras, no llegan al juego.</p></div>
            <button className={`go b ${c.buttons.dpadSpeed ? "si" : ""}`} role="switch" aria-checked={c.buttons.dpadSpeed} onClick={() => guarda({ ...c, buttons: { ...c.buttons, dpadSpeed: !c.buttons.dpadSpeed } })}>{c.buttons.dpadSpeed ? "Sí" : "No"}</button>
          </div>
          <p className="soft">El stick izquierdo es el acelerador: adelante arranca la cinta y sube la velocidad; atrás la baja y, mantenido un segundo, la deja al mínimo sin parar al personaje. Para pararlo, un toque del botón de parar; manteniéndolo, se para la cinta. En combate, en un diálogo, a caballo o en un vehículo, el mando pasa tal cual.</p>
        </div>
      ) : (
        <div className="ajustes">
          {num1("run", "A tope", 0.1, "km/h", "A esta velocidad tuya el personaje esprinta a tope. Hasta aquí sube el stick, y a esta salta al pulsarlo. Al cambiarla, trotar y esprintar se ajustan en proporción.")}
          {num1("maxSpeed", "Velocidad máxima", 0.1, "km/h", "Nunca más rápido, tampoco con los botones de la cinta. Si va más rápida, se baja.")}
          <div className="ajuste">
            <div><h3>Inclinarse con las cuestas del juego</h3><p className="soft">Cuesta arriba, la cinta se inclina con el terreno, hasta el máximo. Cuesta abajo, llana. Mientras el juego cuenta, manda siempre él: lo que cambies en la cinta se deshace. Hace falta el mod.</p></div>
            <button className={`go b ${c.slope ? "si" : ""}`} role="switch" aria-checked={c.slope} onClick={() => guarda({ ...c, slope: !c.slope })}>{c.slope ? "Sí" : "No"}</button>
          </div>
          <Interruptor nombre="Usar la cámara de la cinta" texto="Con una cámara de K-Fitness que vea la cinta: si deja de verte andar (quieto en los laterales, o te has bajado), el personaje se para y la cinta va al mínimo, como con un toque del botón central. Tarda unos 2,5 segundos, y solo por encima de 1 km/h: al mínimo los pasos son muy cortos y no siempre los ve. La velocidad la sigue poniendo la cinta." on={c.camera} cambia={() => guarda({ ...c, camera: !c.camera })} />
          <Interruptor nombre="Bajar al quedarse sin aguante" texto="Cuando el personaje se agota esprintando, la cinta baja a trotar con él. No sube sola, y para volver a esprintar hay que pulsar L3 cuando se recupere; con el stick sube, pero trotando. Hace falta el mod." on={c.rest} cambia={() => guarda({ ...c, rest: !c.rest })} />
          {num1("slopePart", "Qué parte de la cuesta", 0.05, "", "1 es la misma del juego, que son muy empinadas; 0,33, un tercio.", 2)}
          {num1("maxIncline", "Inclinación máxima", 1, "%", "Si la cinta pasa de aquí, se baja.", 0)}
          {num1("throttle", "Fuerza del acelerador", 0.1, "km/h/s", "Con el stick a fondo, lo que cambia la velocidad cada segundo. La cinta no va más deprisa de lo que da.")}
          {num1("step", "Escalón", 0.1, "km/h", "Lo que cambia cada toque del stick (o de la cruceta). Mantenido, sigue cambiando.")}
          {num1("beltRate", "Lo que acelera la cinta", 0.1, "km/h/s", "La cinta marca ya la velocidad pedida aunque tarde en llegar: el personaje acelera a este ritmo.")}
          {num1("brakeRate", "Lo que frena la cinta", 0.1, "km/h/s", "Lo mismo al frenar. Si el personaje se para antes que tú, bájalo; si se para después, súbelo.")}
        </div>
      )}
      {msg && <p className="error">{msg}</p>}
    </>
  );
}
