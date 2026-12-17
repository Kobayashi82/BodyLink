import { useEffect, useRef } from "react";
import { anima, Muneco, type Pedido, pintaYa } from "./figura/pinta";

/**
 * El muñeco de K-Fitness (la carpeta `figura` es la suya, sin cambios: se retoca allí y se copia). `vel` (km/h) y `cuesta`
 * (%): los de la cinta; con `vel` a 0, espera de pie. `quieto`: deja de moverse, para no gastar gráfica mientras se juega.
 */
export default function Figura({ quieto = false, ...p }: Pedido & { quieto?: boolean }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const m = useRef<Muneco>(undefined);
  if (m.current) m.current.op = p;
  const op = useRef(p);
  op.current = p;
  useEffect(() => {
    const c = ref.current!;
    const x = (m.current = new Muneco(c, op.current));
    let para: (() => void) | undefined;
    // Solo se mueve lo que se ve.
    const ojo = new IntersectionObserver((e) => {
      para?.();
      para = undefined;
      if (!e.at(-1)!.isIntersecting) return;
      if (quieto) void pintaYa(x, performance.now());
      else para = anima(x);
    }, { rootMargin: "60px" });
    ojo.observe(c);
    return () => {
      ojo.disconnect();
      para?.();
    };
  }, [quieto]);
  return <canvas ref={ref} aria-hidden />;
}
