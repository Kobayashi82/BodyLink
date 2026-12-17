import { useEffect, useState } from "react";
import { type Config, invoke, NOMBRES } from "./api";
import { Elegir } from "./Combo";
import { Fila, Interruptor, Paso } from "./Controles";
import { eligeTema, TEMAS, tema } from "./temas";

const GRUPOS = [["aspecto", "Aspecto"], ["cinta", "Cinta"], ["mando", "Mando"], ["panel", "Panel"], ["programa", "Programa"]] as const;
type Grupo = (typeof GRUPOS)[number][0];
const BOTONES = NOMBRES.map((n) => ({ valor: n, texto: n }));
type SiNo = "slope" | "rest" | "camera" | "startHidden" | "closeHides" | "hideInGame" | "panelInGame" | "anyGame" | "beep";
type Numero = "run" | "maxSpeed" | "slopePart" | "maxIncline" | "throttle" | "step" | "beltRate" | "brakeRate";

/** Los botones y los límites de la cinta, que pone BodyLink (K-Fitness solo recorta a lo que da la cinta), y el programa. */
export default function Ajustes() {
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
    const games = Object.fromEntries(Object.entries(c.games).map(([g, t]) => [g, { ...t, trotAt: escala(t.trotAt), sprintAt: escala(t.sprintAt) }]));
    return guarda({ ...c, run: tope, trotAt: escala(c.trotAt), sprintAt: escala(c.sprintAt), games });
  };
  const paso = (k: Numero, nombre: string, de: number, unidad: string, texto: string, d = 1) =>
    <Paso nombre={nombre} texto={texto} valor={c[k]} de={de} unidad={unidad} d={d} pon={(v) => void pon(k, v)} />;
  const sino = (k: SiNo, nombre: string, texto: string) => <Interruptor nombre={nombre} texto={texto} on={c[k]} cambia={() => void guarda({ ...c, [k]: !c[k] })} />;
  const btn = (k: "run" | "pause" | "hands", nombre: string, texto: string) => (
    <Fila nombre={nombre} texto={texto}><Elegir etiqueta={nombre} valor={c.buttons[k]} opciones={BOTONES} cambia={(x) => void guarda({ ...c, buttons: { ...c.buttons, [k]: x } })} /></Fila>
  );
  return (
    <>
      <h1>Ajustes</h1>
      <div className="filtros" role="tablist">{GRUPOS.map(([k, t]) => <button key={k} role="tab" aria-selected={grupo === k} onClick={() => (sessionStorage.setItem("ajustes", k), setGrupo(k))}>{t}</button>)}</div>
      {grupo === "aspecto" && (
        <div className="ajustes">
          <Fila nombre="Tema" texto="Los mismos de K-Fitness. Cambia también el panel.">
            <div className="opciones temas" role="radiogroup" aria-label="Tema">{TEMAS.map((t) => <button key={t.id} role="radio" aria-checked={color === t.id} onClick={() => (eligeTema(t.id), setColor(t.id))}><i style={{ background: t.fondo, borderColor: t.figura.c }} />{t.nombre}</button>)}</div>
          </Fila>
        </div>
      )}
      {grupo === "cinta" && <>
        <h2 className="titulo">Velocidad</h2>
        <div className="ajustes">
          {paso("run", "A tope", 0.1, "km/h", "A esta velocidad tuya el personaje esprinta a tope. Hasta aquí sube el stick, y a esta salta al pulsarlo. Al cambiarla, trotar y esprintar se ajustan en proporción.")}
          {paso("maxSpeed", "Velocidad máxima", 0.1, "km/h", "Nunca más rápido, tampoco con los botones de la cinta. Si va más rápida, se baja.")}
        </div>
        <h2 className="titulo">Cuestas</h2>
        <div className="ajustes">
          {sino("slope", "Inclinarse con las cuestas del juego", "Cuesta arriba, la cinta se inclina con el terreno, hasta el máximo. Cuesta abajo, llana. Mientras el juego cuenta, manda siempre él: lo que cambies en la cinta se deshace. Hace falta el mod.")}
          {paso("slopePart", "Qué parte de la cuesta", 0.05, "", "1 es la misma del juego, que son muy empinadas; 0,33, un tercio.", 2)}
          {paso("maxIncline", "Inclinación máxima", 1, "%", "Si la cinta pasa de aquí, se baja.", 0)}
        </div>
        <h2 className="titulo">Cuándo actúa sola</h2>
        <div className="ajustes">
          {sino("camera", "Usar la cámara de la cinta", "Con una cámara de K-Fitness que vea la cinta: si deja de verte andar (quieto en los laterales, o te has bajado), el personaje se para y la cinta va al mínimo, como con un toque del botón central. Tarda unos 2,5 segundos, y solo por encima de 1 km/h.")}
          {sino("rest", "Bajar al quedarse sin aguante", "Cuando el personaje se agota esprintando, la cinta baja a trotar con él. No sube sola: para volver a esprintar hay que pulsar L3 cuando se recupere; con el stick sube, pero trotando. Hace falta el mod.")}
          {sino("anyGame", "Llevar la cinta sin un juego conocido", "Para jugar a otros que no están en Juegos. Si no, sin juego el mando no mueve la cinta ni se abre el panel.")}
        </div>
        <h2 className="titulo">Cómo responde</h2>
        <div className="ajustes">
          {paso("throttle", "Fuerza del acelerador", 0.1, "km/h/s", "Con el stick a fondo, lo que cambia la velocidad cada segundo. La cinta no va más deprisa de lo que da.")}
          {paso("step", "Escalón", 0.1, "km/h", "Lo que cambia cada toque del stick (o de la cruceta). Mantenido, sigue cambiando.")}
          {paso("beltRate", "Lo que acelera la cinta", 0.1, "km/h/s", "La cinta marca ya la velocidad pedida aunque tarde en llegar: el personaje acelera a este ritmo.")}
          {paso("brakeRate", "Lo que frena la cinta", 0.1, "km/h/s", "Lo mismo al frenar. Si el personaje se para antes que tú, bájalo; si se para después, súbelo.")}
        </div>
      </>}
      {grupo === "mando" && <>
        <div className="ajustes">
          {btn("run", "Saltar a correr", "Con la cinta en marcha, la pone a la velocidad de correr; otra vez, vuelve a la de antes. No llega al juego.")}
          {btn("pause", "Parar", "Un toque: el personaje se para y la cinta va al mínimo. Mantenido: la cinta se para y el mando pasa tal cual. No llega al juego.")}
          {btn("hands", "Manos libres", "Un toque: el stick mueve al personaje y la cinta va al mínimo (coger flores, andar por una casa). Otro, o el de parar: vuelve la cinta. No llega al juego.")}
          <Interruptor nombre="Cruceta arriba y abajo" texto="Con la cinta en marcha, sube o baja la velocidad a pasos. Mientras, no llegan al juego." on={c.buttons.dpadSpeed} cambia={() => void guarda({ ...c, buttons: { ...c.buttons, dpadSpeed: !c.buttons.dpadSpeed } })} />
          {sino("beep", "Pitar", "Agudo al entrar en manos libres, grave al volver a la cinta, y tres notas bajando cuando el personaje se queda sin aguante.")}
        </div>
        <p className="ojo">El stick izquierdo es el acelerador: adelante arranca la cinta y sube la velocidad; atrás la baja y, mantenido un segundo, la deja al mínimo sin parar al personaje. En combate, en un diálogo, a caballo o en un vehículo, el mando pasa tal cual.</p>
      </>}
      {grupo === "panel" && (
        <div className="ajustes">
          <PantallaPanel valor={c.panelScreen} cambia={(x) => void guarda({ ...c, panelScreen: x }).then(() => invoke("mueve_panel"))} />
          {sino("panelInGame", "Abrir el panel al empezar a jugar", "En su pantalla, sin quitarle el sitio al juego. Se cierra solo al cerrar el juego, con Esc o con su botón.")}
        </div>
      )}
      {grupo === "programa" && (
        <div className="ajustes">
          <ConWindows />
          {sino("startHidden", "Empezar escondido", "Al abrirlo, solo el icono junto al reloj, sin ventana.")}
          {sino("closeHides", "Al cerrar la ventana, seguir junto al reloj", "Si no, se cierra del todo y el juego se queda sin mando. Al salir, siempre se para antes la cinta.")}
          {sino("hideInGame", "Esconderse al empezar a jugar", "Cuando se abre uno de los conocidos, los de Juegos.")}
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
    <Fila nombre="Pantalla del panel" texto="Dónde se abre, a pantalla completa. Sin elegir, en la que no sea la principal.">
      <Elegir etiqueta="Pantalla del panel" className="ancho" valor={l.some((x) => x.id === valor) ? valor : ""} opciones={[{ valor: "", texto: "La secundaria" }, ...l.map((x) => ({ valor: x.id, texto: x.nombre }))]} cambia={cambia} />
    </Fila>
  );
}

function ConWindows() {
  const [on, setOn] = useState<boolean>();
  const [msg, setMsg] = useState("");
  useEffect(() => void invoke<boolean>("con_windows").then(setOn, (x) => setMsg(String(x))), []);
  return (
    <Interruptor nombre="Iniciar con Windows" texto={msg || "Escondido junto al reloj. Ojo: mientras BodyLink está abierto hay un mando virtual conectado, y otros juegos lo verán."} on={!!on}
      cambia={() => void invoke<boolean>("pon_con_windows", { on: !on }).then((x) => (setOn(x), setMsg("")), (x) => setMsg(String(x)))} />
  );
}
