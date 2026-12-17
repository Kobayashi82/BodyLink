import { useEffect, useState } from "react";
import { type Config, type Cuestas, invoke, type JuegoConocido, nombreBoton, NOMBRES, type Tuning } from "./api";
import { Elegir } from "./Combo";
import { Fila, Paso } from "./Controles";
import { type Ico, Icono, ICONOS } from "./Iconos";
import Ritmos from "./Ritmos";

const BOTONES = NOMBRES.map((n) => ({ valor: n, texto: nombreBoton(n) }));
const ESTILOS = [{ valor: "hold", texto: "Mantenido" }, { valor: "toggle", texto: "Una pulsación" }, { valor: "tap", texto: "Pulsándolo seguido" }];
const ico = (id: string): Ico => (id in ICONOS ? (id as Ico) : "general");

/** Lo que cambia de un juego a otro. BodyLink ve cuál está abierto y pone lo suyo. `va`: a cuánto va la cinta. */
export default function Juegos({ abierto, va }: { abierto: string | null; va?: number }) {
  const [c, setC] = useState<Config>();
  const [l, setL] = useState<JuegoConocido[]>([]);
  const [cual, setCual] = useState(abierto ?? "kcd2");
  const [msg, setMsg] = useState("");
  const lee = () => Promise.all([invoke<Config>("config").then(setC), invoke<JuegoConocido[]>("juegos").then(setL)]);
  useEffect(() => void lee(), []);
  const j = l.find((x) => x.id === cual);
  if (!c || !j) return null;
  const t = j.tuning;
  const manda = (n: Config) => void invoke("guarda_config", { config: n }).then(() => (setMsg(""), lee()), (x) => setMsg(String(x)));
  const { [cual]: _, ...otros } = c.games;
  const { [cual]: __, ...otrosPre } = c.defaults;
  /** La configuración con estos ajustes en el juego elegido. Los de «los demás» van sueltos. */
  const con = (n: Tuning): Config => {
    if (j.id) return { ...c, games: { ...c.games, [j.id]: n } };
    const { sprint, sprintStyle, ...v } = n;
    return { ...c, ...v, buttons: { ...c.buttons, sprint, sprintStyle } };
  };
  /** Con los predeterminados. */
  const limpia = (n: Tuning): Config => (j.id ? { ...c, games: otros } : con(n));
  const pon = (p: Partial<Tuning>) => manda(con({ ...t, ...p }));
  const paso = (k: "trotAt" | "sprintAt", nombre: string) => <Paso nombre={nombre} valor={t[k]} de={0.1} unidad="km/h" pon={(v) => pon({ [k]: Math.round(v * 100) / 100 })} />;
  const cuesta = (k: keyof Cuestas, nombre: string, texto: string, de: number, unidad: string, por = 1) =>
    <Paso nombre={nombre} texto={texto} valor={t.tilt[k] * por} de={de} unidad={unidad} d={0} pon={(v) => pon({ tilt: { ...t.tilt, [k]: Math.round(v) / por } })} />;
  return (
    <>
      <h1>Juegos</h1>
      <div className="juegos">
        {l.map((x) => (
          <button key={x.id} className={`juego j-${ico(x.id)}`} aria-pressed={cual === x.id} onClick={() => setCual(x.id)}>
            <Icono ico={ico(x.id)} /><b>{x.name}</b>{!!x.id && abierto === x.id && <em>Abierto</em>}
          </button>
        ))}
      </div>
      <div className="bloque">
        <div className="cab">
          <h2>{j.name}</h2>
          <span className="fila">
            {!j.changed && j.factory && <button className="go b" onClick={() => manda({ ...limpia(j.factory!), defaults: otrosPre })}>Volver a los de fábrica</button>}
            <button className="go b" disabled={!j.changed} title={j.changed ? "Deshace tus cambios en este juego" : "Ya tiene los predeterminados"} onClick={() => manda(limpia(j.base))}>Restaurar predeterminados</button>
            <button className="go b" disabled={!j.changed} title={j.changed ? "Al restaurar, volverá a estos ajustes" : "Ya son los predeterminados"} onClick={() => manda({ ...limpia(t), defaults: { ...c.defaults, [cual]: t } })}>Convertir en predeterminados</button>
          </span>
        </div>
        <Ritmos c={c} t={t} va={cual === (abierto ?? "") ? va : undefined} />
      </div>
      <h2 className="titulo">Velocidad</h2>
      <div className="ajustes">
        {paso("trotAt", "Trotar desde")}
        {paso("sprintAt", "Esprintar desde")}
        <Paso nombre="Stick al andar" texto="Cuánto se inclina para que el personaje ande." valor={t.stickWalk * 100} de={5} unidad="%" d={0} pon={(v) => pon({ stickWalk: Math.round(v) / 100 })} />
        <Fila nombre="Botón de esprintar" texto="El que usa el juego. BodyLink lo pulsa por ti.">
          <Elegir etiqueta="Botón de esprintar" valor={t.sprint} opciones={BOTONES} cambia={(x) => pon({ sprint: x })} />
        </Fila>
        <Fila nombre="Cómo se pulsa">
          <Elegir etiqueta="Cómo se pulsa" valor={t.sprintStyle} opciones={ESTILOS} cambia={(x) => pon({ sprintStyle: x as Tuning["sprintStyle"] })} />
        </Fila>
      </div>
      <h2 className="titulo">Cuestas</h2>
      {c.slope ? (
        <div className="ajustes">
          {cuesta("part", "Intensidad", "Con el 100 %, la cinta sube lo mismo que el juego.", 5, "%", 100)}
          {cuesta("meters", "Terreno que se mira", "Con menos metros reacciona antes; con más, los baches no cuentan.", 1, "m")}
          {cuesta("hold", "Esperar a que dure", "Lo que se tiene que mantener la cuesta para que la cinta se mueva.", 1, "s")}
          {cuesta("every", "Tiempo entre cambios", "Con más tiempo, el motor de la cinta se desgasta menos.", 5, "s")}
          {cuesta("step", "Cambio mínimo", "Por debajo de esta diferencia, la cinta no se mueve.", 1, "%")}
        </div>
      ) : <p className="bloque soft">Las cuestas están desactivadas en Ajustes, Cinta.</p>}
      {msg && <p className="error" role="alert">{msg}</p>}
    </>
  );
}
