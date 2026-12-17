import { invoke as tauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

export const invoke = <T = unknown>(cmd: string, args?: Record<string, unknown>) => tauri<T>(cmd, args);

export type Pad = { buttons: number; lt: number; rt: number; lx: number; ly: number; rx: number; ry: number };
export type Fase = "idle" | "countdown" | "running" | "stopping" | "paused" | "fault";
export type Belt = { phase: Fase; speed: number; incline: number; meters: number; seconds: number; at: number };
export type Game = { combat: boolean; dialog: boolean; mounted: boolean; speed: number; height: number; slope: number; stamina: number | null; at: number };
export type Estado = {
  vivo: { real: Pad | null; fuente: string | null; steam: boolean; virtualPad: Pad; virtualSlot: number | null; virtualError: string | null; belt: Belt | null; nota: string | null; ordenes: string[]; game: Game | null; abierto: string | null; activo: boolean };
  enlace: { kfitness: boolean; cinta: boolean; guiada: boolean; belt: Belt | null; error: string | null };
  motor: { mode: "walk" | "run"; paused: boolean; target: number; standing: boolean; free: boolean; hands: boolean; fleeing: boolean; tired: boolean; locked: boolean; sprinting: boolean; real: number; seen: boolean | null };
  sim: boolean;
};
export type Oculto = { instalado: boolean; activo: boolean; permitido: boolean; mando: boolean; steam: boolean };
export type Punto = { t: number; speed: number; incline: number };
export type Sesion = { total: { seconds: number; meters: number; climbed: number; top: number }; points: Punto[] };
export type Tuning = { trotAt: number; sprintAt: number; stickWalk: number; sprint: string; sprintStyle: "hold" | "toggle" | "tap"; tilt: Cuestas };
/** Cómo sigue la cinta las cuestas: qué parte (0 a 1), en cuántos metros se miran, segundos entre cambios, puntos de diferencia y segundos que se mantienen. */
export type Cuestas = { part: number; meters: number; every: number; step: number; hold: number };
/** `changed`: no tiene los predeterminados (`base`). `factory`: los de fábrica, si los predeterminados los ha puesto el usuario. El de `id` vacío, los que no se conocen. */
export type JuegoConocido = { id: string; name: string; who: string; changed: boolean; tuning: Tuning; base: Tuning; factory: Tuning | null };
export type Config = {
  run: number; maxSpeed: number; maxIncline: number; slope: boolean; rest: boolean; tilt: Cuestas; sprintAt: number; trotAt: number; stickWalk: number; step: number; throttle: number; beltRate: number; brakeRate: number; beep: boolean; startHidden: boolean; closeHides: boolean; hideInGame: boolean; anyGame: boolean; camera: boolean; cameraWait: number; padMouse: boolean; padMouseSpeed: number; panelScreen: string; panelInGame: boolean; games: Record<string, Tuning>; defaults: Record<string, Tuning>;
  buttons: { run: string; pause: string; hands: string; dpadSpeed: boolean; sprint: string; sprintStyle: "hold" | "toggle" | "tap" };
};

/** Los botones, con los valores de XInput, y los nombres de la configuración. */
export const B = { UP: 0x1, DOWN: 0x2, LEFT: 0x4, RIGHT: 0x8, MENU: 0x10, VIEW: 0x20, L3: 0x40, R3: 0x80, LB: 0x100, RB: 0x200, GUIDE: 0x400, A: 0x1000, B: 0x2000, X: 0x4000, Y: 0x8000, ASSIST: 0x10000, CAPTURE: 0x20000, L4: 0x40000, R4: 0x80000, L5: 0x100000, R5: 0x200000 };
export const NOMBRES = ["A", "B", "X", "Y", "LB", "RB", "View", "Menu", "L3", "R3", "Arriba", "Abajo", "Izquierda", "Derecha", "Stadia", "Asistente", "Captura", "L4", "R4", "L5", "R5"];
/** Cómo se llaman en la pantalla. */
const LARGOS: Record<string, string> = { Stadia: "Central", Asistente: "Asistente o ···" };
export const nombreBoton = (n: string) => LARGOS[n] ?? n;
/** Para elegir uno. Los de detrás, solo con el Steam Controller conectado, o si ya es el elegido. */
export const botones = (steam: boolean, elegido: string) => NOMBRES.filter((n) => steam || n === elegido || !/^[LR][45]$/.test(n)).map((n) => ({ valor: n, texto: nombreBoton(n) }));

export const FASES: Record<Fase, string> = { idle: "Parada", countdown: "Cuenta atrás", running: "En marcha", stopping: "Frenando", paused: "En pausa", fault: "Falta la llave" };

export const num = (n: number, d = 1) => n.toFixed(d).replace(".", ",");

/** Pide el estado cada `ms` mientras la pantalla está abierta. */
export function useEstado(ms: number) {
  const [e, setE] = useState<Estado>();
  useEffect(() => {
    let vivo = true;
    const pide = () => void invoke<Estado>("estado").then((x) => vivo && setE(x), () => {});
    pide();
    const t = setInterval(pide, ms);
    return () => (vivo = false, clearInterval(t));
  }, [ms]);
  return e;
}

/** En qué va montado el personaje, según el juego abierto. */
export const montado = (juego: string | null) => (juego === "ds" || juego === "ds2" ? "En un vehículo" : juego === "rdr2" ? "A caballo o en un carro" : "A caballo");
