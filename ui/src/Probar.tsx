import { type Estado, FASES, invoke, num } from "./api";
import Figura from "./Figura";
import { Accion } from "./Iconos";
import Mando from "./Mando";

const CINTAS = [[false, "La cinta de verdad"], [true, "Una simulada"]] as const;

/** Los dos mandos en directo y la cinta, de verdad o simulada. */
export default function Probar({ e }: { e: Estado }) {
  const { vivo: v, motor: m } = e;
  const b = v.belt;
  const boton = (cual: string) => void invoke("boton_sim", { cual });
  return (
    <>
      <div className="cab">
        <h1>Probar</h1>
        <div className="opciones" role="radiogroup" aria-label="Qué cinta se usa">
          {CINTAS.map(([on, t]) => <button key={t} role="radio" aria-checked={e.sim === on} onClick={() => e.sim !== on && void invoke("simula", { on })}>{t}</button>)}
        </div>
      </div>
      <div className={`en-cinta ${b ? "" : "sin"}`}>
        <div className="veloz">
          <small>{e.sim ? "Cinta simulada" : "Cinta"} · {b ? FASES[b.phase].toLowerCase() : "sin datos"}</small>
          <p className="num">{num(b?.speed ?? 0)}<i> km/h</i></p>
        </div>
        <dl>
          <div><dt>Inclinación</dt><dd className="num">{b ? `${num(b.incline, 0)} %` : "—"}</dd></div>
          <div><dt>Recorrido</dt><dd className="num">{b ? `${num(b.meters / 1000, 2)} km` : "—"}</dd></div>
          <div><dt>Modo</dt><dd>{m.mode === "run" ? (m.sprinting ? "Corriendo" : "Hacia correr") : "Andar"}</dd></div>
        </dl>
        {e.sim && (
          <div className="fila">
            <Accion ico="arrancar" principal titulo="Arrancar" texto="Con el botón de la cinta" onClick={() => boton("arrancar")} />
            <Accion ico="parar" titulo="Parar" texto="Con el botón de la cinta" onClick={() => boton("parar")} />
            <Accion ico="menos" titulo="Más despacio" texto="Con el botón de la cinta" onClick={() => boton("menos")} />
            <Accion ico="mas" titulo="Más rápido" texto="Con el botón de la cinta" onClick={() => boton("mas")} />
          </div>
        )}
        <Figura id={(b?.speed ?? 0) >= 7 ? "correr" : "cinta"} vel={b?.phase === "running" ? b.speed : 0} cuesta={b?.incline ?? 0} quieto={!!v.abierto && !document.hasFocus()} />
      </div>
      {v.nota && <p className="bloque aviso-vivo" role="status">{v.nota}</p>}
      <div className="mandos">
        <Mando p={v.real} titulo="Mando real" pie={v.real ? v.fuente ?? "" : "No hay ninguno conectado"} />
        <Mando p={v.virtualPad} titulo="Mando virtual" pie="Es lo que ve el juego" />
      </div>
      <p className="soft ordenes">Órdenes a la cinta: {v.ordenes.length ? v.ordenes.join(" · ") : "ninguna todavía"}.</p>
      <div className="bloque">
        <h2>Cómo probarlo</h2>
        <ol>
          <li>Elige «Una simulada» y mantén el stick izquierdo adelante casi un segundo: la cinta arranca, con su cuenta atrás. El mando vibra (el de Stadia por Bluetooth, no: Windows no le deja).</li>
          <li>Se queda al mínimo, con el personaje quieto. Con el stick, adelante anda y sube, y atrás baja; al soltarlo, se queda.</li>
          <li>Al pasar de la velocidad de esprintar, el sprint del virtual se enciende solo. Pulsar el stick (L3) salta a la de correr, y otra vez vuelve.</li>
          <li>Atrás, mantenido un segundo, deja la cinta al mínimo, y el personaje sigue andando despacio.</li>
          <li>El botón central de Stadia: un toque, el personaje quieto y la cinta al mínimo; ahí, con el stick atrás, anda hacia atrás. Mantenido, la cinta se para y el mando pasa tal cual; otro toque, y vuelve.</li>
        </ol>
      </div>
    </>
  );
}
