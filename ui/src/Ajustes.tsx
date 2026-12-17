import { useEffect, useState } from "react";
import { botones, type Config, invoke } from "./api";
import { Elegir } from "./Combo";
import { Fila, Interruptor, Paso } from "./Controles";
import { eligeTema, TEMAS, tema } from "./temas";

const GRUPOS = [["aspecto", "Aspecto"], ["cinta", "Cinta"], ["botones", "Botones"], ["panel", "Panel"], ["programa", "Programa"]] as const;
type Grupo = (typeof GRUPOS)[number][0];
type SiNo = "slope" | "rest" | "camera" | "startHidden" | "closeHides" | "hideInGame" | "panelInGame" | "anyGame" | "beep" | "padMouse";
type Numero = "run" | "maxSpeed" | "maxIncline" | "cameraWait" | "throttle" | "step" | "beltRate" | "brakeRate";

/** `steam`: el Steam Controller está conectado. Los botones y los límites de la cinta, que pone BodyLink (K-Fitness solo recorta a lo que da la cinta), y el programa. */
export default function Ajustes({ steam }: { steam: boolean }) {
  // El último apartado abierto, mientras no se cierre BodyLink.
  const [grupo, setGrupo] = useState<Grupo>(() => GRUPOS.find(([k]) => k === sessionStorage.getItem("ajustes"))?.[0] ?? "cinta");
  const [c, setC] = useState<Config>();
  const [color, setColor] = useState(tema);
  const [msg, setMsg] = useState("");
  useEffect(() => void invoke<Config>("config").then(setC), []);
  if (!c) return null;
  const guarda = (n: Config) => invoke<Config>("guarda_config", { config: n }).then((x) => (setC(x), setMsg("")), (x) => setMsg(String(x)));
  const pon = (k: Numero, v: number) => {
    const r = Math.round(v * 100) / 100;
    if (k !== "run") return guarda({ ...c, [k]: r });
    // Al cambiar el tope, andar y trotar se estiran con él, desde el mínimo de la cinta.
    const tope = Math.min(Math.max(r, 2), c.maxSpeed), por = (tope - 0.8) / (c.run - 0.8);
    const escala = (x: number) => Math.round((0.8 + (x - 0.8) * por) * 100) / 100;
    const todos = (l: Config["games"]) => Object.fromEntries(Object.entries(l).map(([g, t]) => [g, { ...t, trotAt: escala(t.trotAt), sprintAt: escala(t.sprintAt) }]));
    return guarda({ ...c, run: tope, trotAt: escala(c.trotAt), sprintAt: escala(c.sprintAt), games: todos(c.games), defaults: todos(c.defaults) });
  };
  const paso = (k: Numero, nombre: string, de: number, unidad: string, texto: string, d = 1) =>
    <Paso nombre={nombre} texto={texto} valor={c[k]} de={de} unidad={unidad} d={d} pon={(v) => void pon(k, v)} />;
  const sino = (k: SiNo, nombre: string, texto: string) => <Interruptor nombre={nombre} texto={texto} on={c[k]} cambia={() => void guarda({ ...c, [k]: !c[k] })} />;
  const btn = (k: "run" | "pause" | "hands", nombre: string, texto: string) => (
    <Fila nombre={nombre} texto={texto}><Elegir etiqueta={nombre} valor={c.buttons[k]} opciones={botones(steam, c.buttons[k])} cambia={(x) => void guarda({ ...c, buttons: { ...c.buttons, [k]: x } })} /></Fila>
  );
  return (
    <>
      <h1>Ajustes</h1>
      <div className="filtros" role="tablist">{GRUPOS.map(([k, t]) => <button key={k} role="tab" aria-selected={grupo === k} onClick={() => (sessionStorage.setItem("ajustes", k), setGrupo(k))}>{t}</button>)}</div>
      {grupo === "aspecto" && (
        <div className="ajustes">
          <Fila nombre="Tema">
            <div className="opciones temas" role="radiogroup" aria-label="Tema">{TEMAS.map((t) => <button key={t.id} role="radio" aria-checked={color === t.id} onClick={() => (eligeTema(t.id), setColor(t.id))}><i style={{ background: t.fondo, borderColor: t.figura.c }} />{t.nombre}</button>)}</div>
          </Fila>
        </div>
      )}
      {grupo === "cinta" && <>
        <h2 className="titulo">Velocidad</h2>
        <div className="ajustes">
          {paso("run", "A tope", 0.1, "km/h", "A esta velocidad, el personaje va lo más rápido que puede.")}
          {paso("maxSpeed", "Velocidad máxima", 0.1, "km/h", "La cinta nunca la pasa.")}
        </div>
        <h2 className="titulo">Cuestas</h2>
        <div className="ajustes">
          {sino("slope", "Inclinarse con las cuestas del juego", "Cuesta arriba, la cinta sube con el terreno. En Juegos se ajusta cómo.")}
          {paso("maxIncline", "Inclinación máxima", 1, "%", "Si la cinta pasa de aquí, se baja.", 0)}
        </div>
        <h2 className="titulo">Cuándo actúa sola</h2>
        <div className="ajustes">
          {sino("camera", "Usar la cámara de la cinta", "Si te paras o te bajas, el personaje se para y la cinta va al mínimo.")}
          {c.camera && paso("cameraWait", "Margen de la cámara", 1, "s", "Lo que espera sin verte andar antes de pararte. Si te para andando, súbelo.", 0)}
          {sino("rest", "Bajar al quedarse sin aguante", "La cinta baja a trotar cuando el personaje se agota.")}
          {sino("anyGame", "Llevar la cinta sin un juego conocido", "Para jugar a los que no están en Juegos.")}
        </div>
        <h2 className="titulo">Cómo responde</h2>
        <div className="ajustes">
          {paso("throttle", "Fuerza del acelerador", 0.1, "km/h/s", "Con el stick a fondo, lo que cambia la velocidad cada segundo.")}
          {paso("step", "Escalón", 0.1, "km/h", "Lo que cambia la velocidad con cada toque del stick.")}
          {paso("beltRate", "Lo que acelera la cinta", 0.1, "km/h/s", "Si el personaje acelera antes que tú, bájalo.")}
          {paso("brakeRate", "Lo que frena la cinta", 0.1, "km/h/s", "Si el personaje se para antes que tú, bájalo; si se para después, súbelo.")}
        </div>
      </>}
      {grupo === "botones" && (
        <div className="ajustes">
          {btn("run", "Saltar a correr", "Pone la cinta a tope. Otra vez, vuelve a la de antes.")}
          {btn("pause", "Parar", "Un toque, el personaje se para. Mantenido, se para la cinta.")}
          {btn("hands", "Manos libres", "El stick mueve al personaje con la cinta al mínimo. Otra vez, vuelves a andar tú.")}
          <Interruptor nombre="Cruceta arriba y abajo" texto="También cambian la velocidad de la cinta." on={c.buttons.dpadSpeed} cambia={() => void guarda({ ...c, buttons: { ...c.buttons, dpadSpeed: !c.buttons.dpadSpeed } })} />
          {steam && sino("padMouse", "Paneles táctiles como ratón", "El derecho mueve el ratón y el izquierdo es la rueda; al pulsarlos, clic y clic derecho.")}
          {steam && c.padMouse && <Paso nombre="Velocidad del ratón" valor={c.padMouseSpeed * 100} de={10} unidad="%" d={0} pon={(v) => void guarda({ ...c, padMouseSpeed: Math.round(v) / 100 })} />}
          {sino("beep", "Pitar", "Al entrar y salir de manos libres, y al quedarse sin aguante.")}
        </div>
      )}
      {grupo === "panel" && (
        <div className="ajustes">
          <PantallaPanel valor={c.panelScreen} cambia={(x) => void guarda({ ...c, panelScreen: x }).then(() => invoke("mueve_panel"))} />
          {sino("panelInGame", "Abrir el panel al empezar a jugar", "Se cierra solo al cerrar el juego.")}
        </div>
      )}
      {grupo === "programa" && (
        <div className="ajustes">
          <ConWindows />
          {sino("startHidden", "Empezar escondido", "Solo el icono junto al reloj.")}
          {sino("closeHides", "Al cerrar la ventana, seguir junto al reloj", "Si no, se cierra del todo y la cinta se para.")}
          {sino("hideInGame", "Esconderse al empezar a jugar", "La ventana se quita de en medio.")}
        </div>
      )}
      {msg && <p className="error" role="alert">{msg}</p>}
    </>
  );
}

function PantallaPanel({ valor, cambia }: { valor: string; cambia: (x: string) => void }) {
  const [l, setL] = useState<{ id: string; nombre: string }[]>([]);
  useEffect(() => void invoke<{ id: string; nombre: string }[]>("pantallas").then(setL), []);
  return (
    <Fila nombre="Pantalla del panel" texto="Se abre y se cierra con F11.">
      <Elegir etiqueta="Pantalla del panel" className="ancho" valor={l.some((x) => x.id === valor) ? valor : ""} opciones={[{ valor: "", texto: "La secundaria" }, ...l.map((x) => ({ valor: x.id, texto: x.nombre }))]} cambia={cambia} />
    </Fila>
  );
}

function ConWindows() {
  const [on, setOn] = useState<boolean>();
  const [msg, setMsg] = useState("");
  useEffect(() => void invoke<boolean>("con_windows").then(setOn, (x) => setMsg(String(x))), []);
  return (
    <Interruptor nombre="Iniciar con Windows" texto={msg || "Se queda junto al reloj. Otros juegos verán su mando virtual."} on={!!on}
      cambia={() => void invoke<boolean>("pon_con_windows", { on: !on }).then((x) => (setOn(x), setMsg("")), (x) => setMsg(String(x)))} />
  );
}
