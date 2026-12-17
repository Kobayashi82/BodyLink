import { useEffect, useState } from "react";
import { type Config, invoke, type JuegoConocido, NOMBRES, type Tuning } from "./api";
import { Elegir } from "./Combo";
import { Fila, Paso } from "./Controles";
import { type Ico, Icono, ICONOS } from "./Iconos";
import Ritmos from "./Ritmos";

const BOTONES = NOMBRES.map((n) => ({ valor: n, texto: n }));
const ESTILOS = [{ valor: "hold", texto: "Mantener pulsado" }, { valor: "toggle", texto: "Una pulsación" }, { valor: "tap", texto: "Mantener para correr, seguido para esprintar" }];
const ico = (id: string): Ico => (id in ICONOS ? (id as Ico) : "general");

/** Lo que cambia de un juego a otro. BodyLink ve cuál está abierto y pone lo suyo. `va`: a cuánto va la cinta. */
export default function Juegos({ abierto, va }: { abierto: string | null; va?: number }) {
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
  const paso = (k: "trotAt" | "sprintAt" | "stickWalk", nombre: string, de: number, unidad: string, texto: string, d = 1) =>
    <Paso nombre={nombre} texto={texto} valor={t[k]} de={de} unidad={unidad} d={d} pon={(v) => void pon({ [k]: Math.round(v * 100) / 100 })} />;
  const { [cual]: _, ...sin } = c.games;
  const ficha = (id: string, nombre: string, pie: string) => (
    <button key={id} className={`juego j-${ico(id)}`} aria-pressed={cual === id} onClick={() => setCual(id)}>
      <Icono ico={ico(id)} /><b>{nombre}</b><small>{pie}</small>{!!id && abierto === id && <em>Abierto</em>}
    </button>
  );
  return (
    <>
      <h1>Juegos</h1>
      <div className="juegos">
        {l.map((x) => ficha(x.id, x.name, x.own ? "Con tus cambios" : x.id === "kcd2" ? "Con los generales" : "Ya medido"))}
        {ficha("", "Los demás", "Ajustes generales")}
      </div>
      <div className="bloque">
        <div className="cab">
          <h2>{j?.name ?? "Los demás juegos"}</h2>
          <p className="soft">{!j ? "Para cualquiera que no esté en la lista." : j.own ? "Tiene ajustes tuyos." : j.id === "kcd2" ? "Usa los generales hasta que cambies algo aquí." : "Vienen medidos para él. Al cambiar algo, pasan a ser tuyos."}</p>
        </div>
        <Ritmos c={c} t={t} va={cual === (abierto ?? "") ? va : undefined} />
      </div>
      <div className="ajustes">
        {paso("trotAt", "Trotar desde", 0.1, "km/h", "Por debajo, el personaje anda; desde aquí, trota.")}
        {paso("sprintAt", "Esprintar desde", 0.1, "km/h", "Desde aquí, el personaje esprinta (y gasta aguante).")}
        {paso("stickWalk", "Stick al andar", 0.05, "", "Lo que se inclina (de 0 a 1) para que ande. En Kingdom Come II, entre 0,35 y 0,7.", 2)}
        <Fila nombre="Botón de esprintar del juego" texto="BodyLink lo pulsa solo al llegar a esa velocidad; tú no tienes que hacer nada. Pon el que use el juego.">
          <Elegir etiqueta="Botón de esprintar del juego" valor={t.sprint} opciones={BOTONES} cambia={(x) => void pon({ sprint: x })} />
        </Fila>
        <Fila nombre="Cómo lo pulsa" texto="Según el juego: apretado mientras corres, o una vez para empezar y otra para acabar.">
          <Elegir etiqueta="Cómo lo pulsa" className="ancho" valor={t.sprintStyle} opciones={ESTILOS} cambia={(x) => void pon({ sprintStyle: x as Tuning["sprintStyle"] })} />
        </Fila>
        {j?.own && <Fila nombre="Tus cambios" texto="Quitarlos y volver a los que trae."><button className="go b" onClick={() => void manda({ ...c, games: sin })}>Volver a los de inicio</button></Fila>}
      </div>
      {msg && <p className="error" role="alert">{msg}</p>}
    </>
  );
}
