import { type CSSProperties, useId } from "react";
import { B, type Pad } from "./api";

type Sitio = [number, number];
/** Dónde va cada cosa en cada mando. */
type Modelo = "xbox" | "stadia" | "steam";
const MODELOS: Record<Modelo, Record<"cruceta" | "letras" | "izq" | "der" | "guia" | "vista" | "menu", Sitio>> = {
  xbox: { izq: [98, 112], der: [246, 166], cruceta: [154, 166], letras: [302, 112], guia: [200, 82], vista: [174, 112], menu: [226, 112] },
  stadia: { izq: [146, 164], der: [254, 164], cruceta: [98, 112], letras: [302, 112], guia: [200, 164], vista: [166, 86], menu: [234, 86] },
  steam: { izq: [152, 126], der: [248, 126], cruceta: [98, 108], letras: [302, 108], guia: [200, 158], vista: [172, 82], menu: [228, 82] },
};
const CUERPO = "M106 58C126 50 150 56 170 60H230C250 56 274 50 294 58C334 64 350 92 362 132C377 180 386 220 364 240C344 257 318 242 300 220C286 203 276 198 258 198H142C124 198 114 203 100 220C82 242 56 257 36 240C14 220 23 180 38 132C50 92 66 64 106 58Z";
const GATILLO = "M72 60C70 26 84 8 110 6C136 4 152 16 156 50C130 40 96 44 72 60Z";

/** Un mando dibujado, con lo que tiene pulsado ahora. */
export default function Mando({ p, titulo, pie, modelo }: { p: Pad | null; titulo: string; pie: string; modelo: Modelo }) {
  const id = useId();
  const x = p ?? { buttons: 0, lt: 0, rt: 0, lx: 0, ly: 0, rx: 0, ry: 0 };
  const m = MODELOS[modelo];
  const on = (b: number) => (x.buttons & b ? "on" : "");
  const en = ([a, b]: Sitio) => `translate(${a} ${b})`;
  const stick = (s: Sitio, sx: number, sy: number, b: number) => (
    <g className={`stick ${on(b)}`} transform={en(s)}>
      <circle r="27" className="aro" /><circle r="23" className="hueco" />
      <g transform={`translate(${(sx / 32767) * 11} ${(-sy / 32767) * 11})`}><circle r="16" className="seta" /><circle r="10.500" className="hoyo" /></g>
    </g>
  );
  const letra = (dx: number, dy: number, b: number, t: string, c: string) => (
    <g className={`letra ${on(b)}`} style={{ "--c": c } as CSSProperties} transform={`translate(${dx} ${dy})`}><circle r="12" /><text y="4.700">{t}</text></g>
  );
  // El derecho es el izquierdo en el espejo.
  const lado = (espejo: boolean, nivel: number, b: number) => (
    <g transform={espejo ? "translate(400 0) scale(-1 1)" : undefined}>
      <clipPath id={`${id}${espejo}`}><path d={GATILLO} /></clipPath>
      <path d={GATILLO} className="gatillo" />
      <rect x="66" width="94" y={46 - (nivel / 255) * 42} height="60" clipPath={`url(#${id}${espejo})`} className="gatillo-lleno" opacity={nivel > 4 ? 1 : 0} />
      <path d="M77 59C94 45 124 40 152 48" className="corte" />
      <path d="M77 59C94 45 124 40 152 48" className={`hombro ${on(b)}`} />
    </g>
  );
  return (
    <figure className={`mando ${p ? "" : "sin"}`}>
      <figcaption><h2>{titulo}</h2><small>{pie}</small></figcaption>
      <svg viewBox="10 0 380 254" role="img" aria-label={`${titulo}. ${pie}`}>
        {lado(false, x.lt, B.LB)}{lado(true, x.rt, B.RB)}
        <path d={CUERPO} className="cuerpo" />
        {stick(m.izq, x.lx, x.ly, B.L3)}{stick(m.der, x.rx, x.ry, B.R3)}
        <g className="cruceta" transform={en(m.cruceta)}>
          <circle r="27" className="aro" />
          <path d="M-7-21H7V-7H21V7H7V21H-7V7H-21V-7H-7Z" />
          <path className={on(B.UP)} d="M-5-20H5V-8L0-3L-5-8Z" /><path className={on(B.DOWN)} d="M-5 20H5V8L0 3L-5 8Z" />
          <path className={on(B.LEFT)} d="M-20-5V5H-8L-3 0L-8-5Z" /><path className={on(B.RIGHT)} d="M20-5V5H8L3 0L8-5Z" />
        </g>
        <g transform={en(m.letras)}>
          {letra(0, 22, B.A, "A", "#7ccf5b")}{letra(22, 0, B.B, "B", "#f0705c")}{letra(-22, 0, B.X, "X", "#5aa5f0")}{letra(0, -22, B.Y, "Y", "#f0c53a")}
        </g>
        <rect x="-9" y="-5" width="18" height="10" rx="5" className={`chico ${on(B.VIEW)}`} transform={en(m.vista)} />
        <rect x="-9" y="-5" width="18" height="10" rx="5" className={`chico ${on(B.MENU)}`} transform={en(m.menu)} />
        <circle r="10" className={`chico ${on(B.GUIDE)}`} transform={en(m.guia)} />
        {modelo === "stadia" && <><circle cx="186" cy="118" r="6.500" className={`chico ${on(B.ASSIST)}`} /><circle cx="214" cy="118" r="6.500" className={`chico ${on(B.CAPTURE)}`} /></>}
        {modelo === "steam" && <>
          <rect x="-17" y="-17" width="34" height="34" rx="8" className="aro" transform="translate(146 175) rotate(12)" /><rect x="-17" y="-17" width="34" height="34" rx="8" className="aro" transform="translate(254 175) rotate(-12)" />
          <rect x="191" y="178" width="18" height="10" rx="5" className={`chico ${on(B.ASSIST)}`} />
          {([[B.L4, 62, 168, 12], [B.L5, 54, 198, 12], [B.R4, 338, 168, -12], [B.R5, 346, 198, -12]] as const).map(([b, cx, cy, g]) => <rect key={b} x="-5" y="-12" width="10" height="24" rx="5" className={`chico ${on(b)}`} transform={`translate(${cx} ${cy}) rotate(${g})`} />)}
        </>}
      </svg>
    </figure>
  );
}
