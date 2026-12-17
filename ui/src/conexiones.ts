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
    c("kfitness", "kfitness", "K-Fitness", e.sim ? ["gris", "No hace falta: estás con la cinta simulada."] : k.kfitness ? ["bien", "Conectado. Es el que tiene la cinta."] : [falta, "No responde. Ábrelo: es el que tiene la cinta.", "abre K-Fitness"]),
    c("cinta", "cinta", "Cinta", e.sim ? ["bien", "La simulada, en Probar."]
      : !k.kfitness ? ["gris", "Sin K-Fitness no se sabe."]
      : !k.cinta ? [falta, "K-Fitness no la ve: ¿está encendida?", "enciende la cinta"]
      : b?.phase === "fault" ? ["mal", "Llave quitada o avería.", "pon la llave de la cinta"]
      : ["bien", `${FASES[b?.phase ?? "idle"]}${b && b.phase === "running" ? `, a ${num(b.speed)} km/h` : ""}.`]),
    c("camara", "camara", "Cámara", !camara ? ["gris", "No se usa: está quitada en Ajustes, Cinta."]
      : e.sim || b?.phase !== "running" ? ["gris", "Mira si andas cuando la cinta está en marcha."]
      : m.seen == null ? ["gris", "No hay ninguna, o aún no sabe si andas."]
      : m.seen ? ["bien", "Te ve andar en la cinta."] : ["aviso", "No te ve andar en la cinta."]),
    c("mando", "mando", "Mando", v.real ? ["bien", `Conectado: ${v.fuente}.`] : [falta, "No se ve ninguno. El de Stadia se lee directamente: enciéndelo con su botón central.", "enciende el mando"]),
    c("virtual", "virtual", "Virtual", v.virtualError ? ["mal", `${v.virtualError}. Es el mando que ve el juego.`, "arregla el mando virtual (ViGEmBus)"] : ["bien", `Listo${v.virtualSlot !== null ? ` (XInput ${v.virtualSlot + 1})` : ""}. Es el que debe usar el juego.`]),
    c("oculto", "oculto", "HidHide", !o ? ["gris", "Mirando cómo está…"]
      : !o.instalado ? [falta, "Sin instalar. Esconde el mando real, para que el juego no vea dos.", "instala HidHide"]
      : !o.activo ? [falta, "Apagado: el juego verá los dos mandos.", "activa HidHide"]
      : !o.mando ? [falta, "El mando de Stadia no está en su lista de ocultos.", "oculta el mando en HidHide"]
      : !o.permitido ? [falta, "Falta dar permiso a BodyLink en su lista de programas.", "da permiso a BodyLink en HidHide"]
      : ["bien", "Esconde el mando real: el juego solo ve el virtual."]),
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
