import { type Estado, FASES, num, type Oculto } from "./api";
import type { Ico } from "./Iconos";

/** `bien`, funciona; `aviso`, hace falta para jugar, pero aún no hay juego; `mal`, hace falta ya; `gris`, ahora no cuenta. */
export type Nivel = "bien" | "aviso" | "mal" | "gris";
export type Conexion = { id: string; ico: Ico; nombre: string; nivel: Nivel; texto: string; /** Lo que hay que hacer, en imperativo. */ pide?: string };

/** Cada cosa de la que depende BodyLink, y cómo está. `camara`: si se usa, según los ajustes. */
export function conexiones(e: Estado, o: Oculto | undefined, camara: boolean): Conexion[] {
  const { vivo: v, enlace: k, motor: m } = e;
  const b = v.belt;
  // Sin jugar, que la cinta o el mando estén apagados es lo normal.
  const falta: Nivel = v.activo ? "mal" : "aviso";
  const c = (id: string, ico: Ico, nombre: string, [nivel, texto, pide]: [Nivel, string, string?]): Conexion => ({ id, ico, nombre, nivel, texto, pide });
  return [
    c("kfitness", "kfitness", "K-Fitness", e.sim ? ["gris", "No hace falta con la cinta simulada."] : k.kfitness ? ["bien", "Conectado."] : [falta, "Ábrelo: es el que habla con la cinta.", "abre K-Fitness"]),
    c("cinta", "cinta", "Cinta", e.sim ? ["bien", "Simulada."]
      : !k.kfitness ? ["gris", "Sin K-Fitness no se sabe."]
      : !k.cinta ? [falta, "Sin conectar. Enciéndela.", "enciende la cinta"]
      : b?.phase === "fault" ? ["mal", "Falta la llave de seguridad.", "pon la llave de la cinta"]
      : ["bien", b?.phase === "running" ? `En marcha, a ${num(b.speed)} km/h.` : `${FASES[b?.phase ?? "idle"]}.`]),
    c("camara", "camara", "Cámara", !camara ? ["gris", "Desactivada en Ajustes."]
      : e.sim || b?.phase !== "running" ? ["gris", "Se enciende al andar."]
      : m.seen == null ? ["gris", "Buscándote."]
      : m.seen ? ["bien", "Te ve andar."] : ["aviso", "No te ve andar."]),
    c("mando", "mando", "Mando", v.real ? ["bien", `${v.fuente}, conectado.`] : [falta, "Sin conectar. Enciéndelo.", "enciende el mando"]),
    c("virtual", "virtual", "Virtual", v.virtualError ? ["mal", v.virtualError, "instala ViGEmBus"] : ["bien", "El mando que usa el juego."]),
    c("oculto", "oculto", "Oculto", !o ? ["gris", "Comprobando."]
      : !o.instalado ? [falta, "Sin HidHide, el juego ve dos mandos a la vez.", "instala HidHide"]
      : !o.activo ? [falta, "HidHide está apagado: el juego ve dos mandos.", "activa HidHide"]
      : !o.permitido ? [falta, "HidHide no deja que BodyLink vea el mando.", "da permiso a BodyLink en HidHide"]
      : !o.mando ? [falta, "El juego también ve tu mando. Apágalo y enciéndelo.", "reinicia el mando"]
      : o.steam ? [falta, "Steam aún ve tu mando. Desenchufa su receptor y vuelve a enchufarlo.", "vuelve a enchufar el receptor del mando"]
      : ["bien", "El juego solo ve el mando virtual."]),
  ];
}

/** «Enciende la cinta y el mando.», sin repetir el verbo. */
export function loQueFalta(l: Conexion[]): string {
  let verbo = "";
  const t = l.flatMap((x) => x.pide ?? []).map((x) => {
    const [v, ...resto] = x.split(" ");
    const igual = v === verbo;
    verbo = v;
    return igual ? resto.join(" ") : x;
  });
  const s = t.length > 1 ? `${t.slice(0, -1).join(", ")} y ${t.at(-1)}` : t[0] ?? "";
  return s && `${s[0].toUpperCase()}${s.slice(1)}.`;
}
