import { type Estado, montado } from "./api";

/** `anda`, `corre`, `libre`, `aviso`, `quieto` o `mal`: el color del bloque (el del panel y el de Inicio). */
export type Situacion = { titulo: string; texto: string; clase: string };

/** BodyLink lleva la cinta, y está conectada: tiene sentido pararla o seguir. */
export const sePuedeParar = (e: Estado) => e.vivo.activo && !!e.vivo.belt;

/** Qué está pasando entre la cinta y el juego, en dos palabras, y qué se puede hacer. */
export function situacion(e: Estado): Situacion {
  const { motor: m, vivo: v, enlace: k } = e;
  const b = v.belt, g = v.game;
  if (!b) return { titulo: "Sin cinta", texto: k.kfitness || e.sim ? "Enciende la cinta." : "Abre K-Fitness.", clase: "mal" };
  if (b.phase === "fault") return { titulo: "Falta la llave", texto: "Pon la llave de seguridad.", clase: "mal" };
  if (b.phase === "countdown") return { titulo: "Preparado", texto: "La cinta arranca ya.", clase: "aviso" };
  if (b.phase === "stopping") return { titulo: "Frenando", texto: "No te bajes hasta que se pare.", clase: "aviso" };
  if (m.paused) return { titulo: "En pausa", texto: "Toca el botón central para volver.", clase: "quieto" };
  const suelto = g?.combat ? "En combate" : g?.dialog ? "En un diálogo" : g?.mounted ? montado(e.vivo.abierto) : "Mando normal";
  if (b.phase !== "running") return { titulo: m.free && !m.hands ? suelto : "Cinta parada", texto: m.free ? "El mando va normal." : "Mantén el stick adelante para arrancar.", clase: "quieto" };
  if (m.hands) return { titulo: "Manos libres", texto: "El Asistente vuelve a la cinta.", clase: "libre" };
  if (m.free) return { titulo: suelto, texto: "Mando normal, cinta al mínimo.", clase: "libre" };
  if (m.tired) return { titulo: "Sin aguante", texto: "Trota hasta que se recupere.", clase: "aviso" };
  if (m.fleeing) return { titulo: "Huyendo", texto: "Botón central para plantarte y pelear.", clase: "corre" };
  if (m.standing) return m.real > 1.1 ? { titulo: "Parándose", texto: "La cinta baja al mínimo.", clase: "quieto" } : { titulo: "Quieto", texto: "Stick adelante para andar.", clase: "quieto" };
  if (m.sprinting) return { titulo: "Esprintando", texto: g?.stamina !== null && g && g.stamina < 0.25 ? "Queda poco aguante." : "A tope.", clase: "corre" };
  if (v.virtualPad.ly > 30000) return { titulo: "Trotando", texto: m.locked ? "Recuperado: L3 para esprintar." : "", clase: "anda" };
  return { titulo: "Andando", texto: "", clase: "anda" };
}

export const reloj = (s: number) => {
  const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, x = Math.floor(s) % 60, d = (n: number) => String(n).padStart(2, "0");
  return h ? `${h}:${d(m)}:${d(x)}` : `${m}:${d(x)}`;
};
