import type { ReactNode } from "react";

/** Todos a trazo, en 24 × 24, como los de K-Fitness. */
const MANDO = "M7.5 6.500h9a5 5 0 0 1 4.900 4l1 4.700a2.400 2.400 0 0 1-4.300 1.900L16 14.500H8l-2.100 2.600a2.400 2.400 0 0 1-4.300-1.900l1-4.700a5 5 0 0 1 4.900-4z";
export const ICONOS = {
  inicio: <path d="M4 11l8-7 8 7v8.500a1 1 0 0 1-1 1h-4.500V14h-5v6.500H5a1 1 0 0 1-1-1z" />,
  mando: <><path d={MANDO} /><path d="M6.500 10.500h3M8 9v3" /><path d="M15.500 9.500h.01M17.500 11.500h.01" strokeWidth="2.600" /></>,
  virtual: <><path d={MANDO} strokeDasharray="2.600 2.800" /><path d="M6.500 10.500h3M8 9v3" /><path d="M15.500 9.500h.01M17.500 11.500h.01" strokeWidth="2.600" /></>,
  // Una palanca de recreativa.
  juegos: <><path d="M5.500 15.500h13a2 2 0 0 1 2 2v1a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-1a2 2 0 0 1 2-2zM12 15.500V9.500" /><circle cx="12" cy="6.300" r="3.200" /><path d="M16.500 12.800h2" /></>,
  ajustes: <><path d="M4 7h9M17 7h3M4 17h3M11 17h9" /><circle cx="15" cy="7" r="2.300" /><circle cx="9" cy="17" r="2.300" /></>,
  panel: <><rect x="3" y="4.500" width="18" height="12" rx="2" /><path d="M8.500 20.500h7M12 16.500v4" /></>,
  kfitness: <path d="M7 12h10M6 6.500v11M3 9v6M18 6.500v11M21 9v6" />,
  // La cinta de perfil: la base, el brazo y la consola.
  cinta: <><rect x="1.500" y="16" width="18" height="5" rx="2.500" /><path d="M17 16l2.500-11.500M14 3.500l8 1.800M14 9.500l4.200.900M6 18.500h.01M15 18.500h.01" /></>,
  camara: <><path d="M4.500 7H7l1.500-2.500h7L17 7h2.500A1.500 1.500 0 0 1 21 8.500v9a1.500 1.500 0 0 1-1.500 1.500h-15A1.500 1.500 0 0 1 3 17.500v-9A1.500 1.500 0 0 1 4.500 7z" /><circle cx="12" cy="12.800" r="3.500" /></>,
  oculto: <><path d="M10.600 6.200A9.600 9.600 0 0 1 12 6c5 0 8.500 4 9.500 6a14 14 0 0 1-2.700 3.500M6.500 7.800A14.500 14.500 0 0 0 2.500 12c1 2 4.500 6 9.500 6a9.500 9.500 0 0 0 4.200-1M9.900 10a3 3 0 0 0 4.100 4.100" /><path d="M3.500 3.500l17 17" /></>,
  parar: <rect x="7" y="7" width="10" height="10" rx="2" />,
  seguir: <path d="M8.500 5.500v13L19 12z" />,
  arrancar: <path d="M8.500 5.500v13L19 12z" />,
  mas: <path d="M12 5.500v13M5.500 12h13" />,
  menos: <path d="M5.500 12h13" />,
  // Los juegos: una espada, un sombrero, un paquete y un paquete con las olas de la playa.
  general: <path d="M4 5h7v6H4zM13 5h7v6h-7zM4 13h7v6H4zM13 13h7v6h-7z" />,
  kcd2: <path d="M19.500 4.500L9.500 14.500M19.500 4.500h-4L7 13M19.500 4.500v4L11 17M5.500 12l6.500 6.500M8 16l-4 4" />,
  rdr2: <><path d="M2.500 14.500c2 2.500 5.500 3.500 9.500 3.500s7.500-1 9.500-3.500c-1.500.700-3 1-4.500 1L15.500 7c-.400-1.500-2-1.500-3.500-.800C10.500 5.500 8.900 5.500 8.500 7L7 15.500c-1.500 0-3-.300-4.500-1z" /><path d="M7.400 13c3 1 6.200 1 9.200 0" /></>,
  ds: <><path d="M4 8l8-4 8 4v8.500l-8 4-8-4z" /><path d="M4 8l8 4 8-4M12 12v8.500" /></>,
  ds2: <><path d="M6 6.500L12 3.500l6 3v6l-6 3-6-3z" /><path d="M6 6.500l6 3 6-3M12 9.500v6" /><path d="M3 20c1.500-1.500 3-1.500 4.500 0s3 1.500 4.500 0 3-1.500 4.500 0 3 1.500 4.500 0" /></>,
} satisfies Record<string, ReactNode>;
export type Ico = keyof typeof ICONOS;

export const Icono = ({ ico }: { ico: Ico }) => <svg viewBox="0 0 24 24" aria-hidden>{ICONOS[ico]}</svg>;

/** Hacia dónde se abre la ayuda. */
export type Donde = "arriba" | "abajo" | "abajo-dcha";
/** Ayuda de dos líneas (qué es, y un poco más) al pasar el ratón o al enfocar. */
export const Ayuda = ({ titulo, texto, donde = "arriba" }: { titulo: string; texto?: string; donde?: Donde }) => <span className={`ayuda ${donde}`} aria-hidden><b>{titulo}</b>{texto && <span>{texto}</span>}</span>;

/** Un botón redondo de icono, con su ayuda. */
export function Accion({ ico, titulo, texto, onClick, principal, donde }: { ico: Ico; titulo: string; texto?: string; onClick: () => void; principal?: boolean; donde?: Donde }) {
  return (
    <button type="button" className={`accion con-ayuda ${principal ? "principal" : ""}`} aria-label={texto ? `${titulo}. ${texto}` : titulo} onClick={onClick}>
      <Icono ico={ico} /><Ayuda titulo={titulo} texto={texto} donde={donde} />
    </button>
  );
}
