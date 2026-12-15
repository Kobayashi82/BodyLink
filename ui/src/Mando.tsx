import type { CSSProperties } from "react";
import { B, type Pad } from "./api";

/** Un mando de Xbox dibujado, con lo que tiene pulsado ahora. */
export default function Mando({ p, titulo, apagado }: { p: Pad | null; titulo: string; apagado?: string }) {
  const x = p ?? { buttons: 0, lt: 0, rt: 0, lx: 0, ly: 0, rx: 0, ry: 0 };
  const on = (b: number) => (x.buttons & b ? "on" : "");
  const stick = (cx: number, cy: number, sx: number, sy: number, b: number) => (
    <g className={`stick ${on(b)}`}>
      <circle cx={cx} cy={cy} r="26" className="hueco" />
      <circle cx={cx + (sx / 32767) * 16} cy={cy - (sy / 32767) * 16} r="15" className="seta" />
    </g>
  );
  const boton = (cx: number, cy: number, b: number, t: string, c: string) => (
    <g className={`boton ${on(b)}`} style={{ "--c": c } as CSSProperties}>
      <circle cx={cx} cy={cy} r="12" /><text x={cx} y={cy + 5}>{t}</text>
    </g>
  );
  return (
    <figure className={`mando ${p ? "" : "sin"}`}>
      <figcaption>{titulo}</figcaption>
      <svg viewBox="0 0 400 260" role="img" aria-label={titulo}>
        <rect x="64" y="8" width="70" height="14" rx="5" className="gatillo" />
        <rect x="64" y="8" width={(x.lt / 255) * 70} height="14" rx="5" className="gatillo-lleno" />
        <rect x="266" y="8" width="70" height="14" rx="5" className="gatillo" />
        <rect x="266" y="8" width={(x.rt / 255) * 70} height="14" rx="5" className="gatillo-lleno" />
        <rect x="60" y="30" width="80" height="16" rx="8" className={`hombro ${on(B.LB)}`} />
        <rect x="260" y="30" width="80" height="16" rx="8" className={`hombro ${on(B.RB)}`} />
        <path d="M70 60 Q200 40 330 60 Q385 70 392 150 Q398 235 340 245 Q300 250 270 200 L130 200 Q100 250 60 245 Q2 235 8 150 Q15 70 70 60Z" className="cuerpo" />
        {stick(95, 110, x.lx, x.ly, B.L3)}
        {stick(250, 170, x.rx, x.ry, B.R3)}
        <g className="cruceta">
          <rect x="140" y="150" width="18" height="18" className={on(B.UP)} />
          <rect x="140" y="186" width="18" height="18" className={on(B.DOWN)} />
          <rect x="122" y="168" width="18" height="18" className={on(B.LEFT)} />
          <rect x="158" y="168" width="18" height="18" className={on(B.RIGHT)} />
        </g>
        <rect x="170" y="96" width="22" height="12" rx="6" className={`chico ${on(B.VIEW)}`} />
        <rect x="208" y="96" width="22" height="12" rx="6" className={`chico ${on(B.MENU)}`} />
        <circle cx="200" cy="72" r="9" className={`chico ${on(B.GUIDE)}`} />
        <rect x="176" y="122" width="16" height="10" rx="5" className={`chico ${on(B.ASSIST)}`}><title>Asistente</title></rect>
        <rect x="208" y="122" width="16" height="10" rx="5" className={`chico ${on(B.CAPTURE)}`}><title>Captura</title></rect>
        {boton(305, 135, B.A, "A", "#6cc04a")}
        {boton(330, 110, B.B, "B", "#e0533d")}
        {boton(280, 110, B.X, "X", "#3c8de0")}
        {boton(305, 85, B.Y, "Y", "#e8b923")}
      </svg>
      {!p && <p className="soft">{apagado}</p>}
    </figure>
  );
}
