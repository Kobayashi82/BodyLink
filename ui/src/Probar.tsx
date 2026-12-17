import { useEffect, useState } from "react";
import { type Config, type Estado, FASES, invoke, nombreBoton, num } from "./api";
import Figura from "./Figura";
import { Accion } from "./Iconos";
import Mando from "./Mando";

const CINTAS = [[false, "La cinta de verdad"], [true, "Una simulada"]] as const;
const nombre = (b: string) => (b === "Stadia" ? "Botón central" : nombreBoton(b));
const modelo = (f: string | null) => (f === "Xbox" ? "xbox" : f === "Steam Controller" ? "steam" : "stadia");

/** Los dos mandos en directo y la cinta, de verdad o simulada. */
export default function Probar({ e }: { e: Estado }) {
  const { vivo: v } = e;
  const b = v.belt;
  const [c, setC] = useState<Config>();
  useEffect(() => void invoke<Config>("config").then(setC), []);
  const boton = (cual: string) => void invoke("boton_sim", { cual });
  const controles: [string, string][] = c ? [
    ["Stick adelante", "Arranca la cinta y acelera"],
    ["Stick atrás", "Frena. Un segundo, al mínimo"],
    [nombre(c.buttons.run), "Corre, y otra vez, vuelve al paso de antes"],
    [nombre(c.buttons.pause), "Un toque, te paras. Mantenido, se para la cinta"],
    [nombre(c.buttons.hands), "Manos libres: mueves al personaje sin andar"],
  ] : [];
  return (
    <>
      <div className="cab">
        <h1>Mando</h1>
        <div className="opciones" role="radiogroup" aria-label="Qué cinta se usa">
          {CINTAS.map(([on, t]) => <button key={t} role="radio" aria-checked={e.sim === on} onClick={() => e.sim !== on && void invoke("simula", { on })}>{t}</button>)}
        </div>
      </div>
      <div className={`en-cinta ${b ? "" : "sin"}`}>
        <div className="veloz">
          <small>{b ? FASES[b.phase] : "Sin conectar"}</small>
          <p className="num">{num(b?.speed ?? 0)}<i> km/h</i></p>
        </div>
        <dl>
          <div><dt>Inclinación</dt><dd className="num">{b ? `${num(b.incline, 0)} %` : "—"}</dd></div>
          <div><dt>Recorrido</dt><dd className="num">{b ? `${num(b.meters / 1000, 2)} km` : "—"}</dd></div>
        </dl>
        {e.sim && (
          <div className="fila">
            <Accion ico="arrancar" principal titulo="Arrancar" onClick={() => boton("arrancar")} />
            <Accion ico="parar" titulo="Parar" onClick={() => boton("parar")} />
            <Accion ico="menos" titulo="Más despacio" onClick={() => boton("menos")} />
            <Accion ico="mas" titulo="Más rápido" onClick={() => boton("mas")} />
          </div>
        )}
        <Figura id={(b?.speed ?? 0) >= 7 ? "correr" : "cinta"} vel={b?.phase === "running" ? b.speed : 0} cuesta={b?.incline ?? 0} />
      </div>
      <div className="mandos">
        <Mando p={v.real} titulo="Tu mando" pie={v.real ? v.fuente ?? "" : "Sin conectar"} modelo={modelo(v.fuente)} />
        <Mando p={v.virtualPad} titulo="Lo que ve el juego" pie="" modelo="xbox" />
      </div>
      <div className="bloque">
        <h2>Controles</h2>
        <dl className="controles">{controles.map(([t, d]) => <div key={t}><dt>{t}</dt><dd>{d}</dd></div>)}</dl>
      </div>
    </>
  );
}
