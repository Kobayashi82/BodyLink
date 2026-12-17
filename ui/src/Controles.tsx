import type { ReactNode } from "react";
import { num } from "./api";

/** Las filas de Ajustes: el nombre y lo que hace a la izquierda; con qué se cambia, a la derecha. */
export function Fila({ nombre, texto, children }: { nombre: string; texto?: string; children: ReactNode }) {
  return <div><div><h2>{nombre}</h2>{texto && <p className="soft">{texto}</p>}</div>{children}</div>;
}

export function Interruptor({ nombre, texto, on, cambia }: { nombre: string; texto: string; on: boolean; cambia: () => void }) {
  return <Fila nombre={nombre} texto={texto}><button className="go b" role="switch" aria-checked={on} aria-label={nombre} onClick={cambia}>{on ? "Activado" : "Desactivado"}</button></Fila>;
}

export function Paso({ nombre, texto, valor, de, unidad, d = 1, pon }: { nombre: string; texto?: string; valor: number; de: number; unidad: string; d?: number; pon: (v: number) => void }) {
  return (
    <Fila nombre={nombre} texto={texto}>
      <span className="paso">
        <button aria-label={`Menos: ${nombre}`} onClick={() => pon(valor - de)}>−</button>
        <b className="num">{num(valor, d)}{unidad && <small> {unidad}</small>}</b>
        <button aria-label={`Más: ${nombre}`} onClick={() => pon(valor + de)}>+</button>
      </span>
    </Fila>
  );
}
