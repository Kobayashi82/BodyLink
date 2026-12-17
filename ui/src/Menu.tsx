import { type Estado, invoke } from "./api";
import { type Ico, Icono } from "./Iconos";

export type Vista = "inicio" | "juegos" | "probar" | "ajustes";
const SECCIONES: [Vista, string, Ico][] = [["inicio", "Inicio", "inicio"], ["juegos", "Juegos", "mando"], ["probar", "Probar", "probar"]];
export const esVista = (v: string): v is Vista => v === "ajustes" || SECCIONES.some(([x]) => x === v);

/** Como la de K-Fitness: el nombre, los iconos de las secciones y, aparte, lo que no es una sección. */
export default function Cabecera({ vista, ver, e }: { vista: Vista; ver: (v: Vista) => void; e?: Estado }) {
  const pausa = !!e?.motor.paused, anda = e?.vivo.belt?.phase === "running", juego = !!e?.vivo.activo;
  return (
    <header>
      <button className="logo" onClick={() => ver("inicio")} aria-label="BodyLink, ir a Inicio"><strong aria-hidden="true"><LetraB />ody<LetraL />ink</strong></button>
      <button className={`pausa ${pausa ? "on" : anda ? "anda" : ""}`} disabled={!e} onClick={() => invoke("pausa", { on: !pausa })} title={pausa ? "El mando vuelve a llevar la cinta" : "Para la cinta y deja el mando tal cual"}>
        <Icono ico={pausa ? "seguir" : "parar"} />{pausa ? "En pausa: seguir" : "Pausa"}
      </button>
      <nav aria-label="Secciones">
        {SECCIONES.map(([v, t, ico]) => <button key={v} title={t} aria-label={t} className={v === vista ? "on" : ""} aria-current={v === vista ? "page" : undefined} onClick={() => ver(v)}><Icono ico={ico} /></button>)}
      </nav>
      <button className="engrane" aria-disabled={!juego} aria-label="Panel" title={juego ? "Panel a pantalla completa, para verlo desde la cinta" : "El panel se abre con un juego abierto o con la cinta simulada"} onClick={() => juego && void invoke("panel", { on: true })}><Icono ico="panel" /></button>
      <button className={`engrane ${vista === "ajustes" ? "on" : ""}`} aria-label="Ajustes" title="Ajustes" aria-current={vista === "ajustes" ? "page" : undefined} onClick={() => ver("ajustes")}><Icono ico="ajustes" /></button>
    </header>
  );
}

/** La B y la L, con los trazos redondos de la K y la F de K-Fitness. */
const LetraB = () => <svg className="letra-logo b" viewBox="143 238 375 548"><path d="M205 300v424h130a106 106 0 0 0 0-212H205h110a106 106 0 0 0 0-212z" /></svg>;
const LetraL = () => <svg className="letra-logo l" viewBox="143 238 314 548"><path d="M205 300v424h190" /></svg>;
