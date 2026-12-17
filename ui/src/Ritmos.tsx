import { type Config, num, type Tuning } from "./api";

/** Por debajo no anda la cinta. */
const MIN = 0.8;

/** A qué velocidad de la cinta anda, trota y esprinta el personaje, y por dónde va ahora (`va`). */
export default function Ritmos({ c, t, va }: { c: Config; t: Pick<Tuning, "trotAt" | "sprintAt">; va?: number }) {
  const max = Math.max(c.maxSpeed, c.run, t.sprintAt);
  const pct = (v: number) => ((Math.min(max, Math.max(MIN, v)) - MIN) / (max - MIN)) * 100;
  const tramos = ([["anda", "Anda", MIN, t.trotAt], ["trota", "Trota", t.trotAt, t.sprintAt], ["esprinta", "Esprinta", t.sprintAt, c.run], ["tope", "", c.run, max]] as const).filter(([, , a, b]) => b > a);
  // La que no cabe junto a la anterior no sale: está en la ayuda de su tramo.
  const cifras: number[] = [];
  for (const v of [...tramos.map(([, , a]) => a), max]) if (!cifras.length || pct(v) - pct(cifras.at(-1)!) > (v === max ? 18 : 9)) cifras.push(v);
  const dice = `Anda hasta ${num(t.trotAt)} km/h, trota hasta ${num(t.sprintAt)} y esprinta desde ahí, a tope a ${num(c.run)}. Máximo, ${num(max)}.${va === undefined ? "" : ` Ahora, ${num(va)}.`}`;
  return (
    <div className="ritmos" role="img" aria-label={dice}>
      <div className="ritmos-barra">
        {tramos.map(([id, n, a, b]) => (
          <i key={id} className={`r-${id} ${va !== undefined && va >= a && (va < b || id === tramos.at(-1)![0]) ? "aqui" : ""}`} style={{ width: `${pct(b) - pct(a)}%` }} title={id === "tope" ? `Hasta ${num(max)} km/h, el máximo de Ajustes: el personaje ya va a tope` : `${n}: de ${num(a)} a ${num(b)} km/h`}>{n}</i>
        ))}
        {va !== undefined && <u style={{ left: `${pct(va)}%` }} />}
      </div>
      <div className="ritmos-cifras" aria-hidden>
        {cifras.map((v, n) => <span key={v} style={{ left: `${pct(v)}%` }} className={n ? (pct(v) > 94 ? "ultima" : "") : "primera"}>{num(v)}{n === cifras.length - 1 && " km/h"}</span>)}
      </div>
    </div>
  );
}
