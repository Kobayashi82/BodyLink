import { useEffect, useState } from "react";
import Ajustes from "./Ajustes";
import { useEstado } from "./api";
import Inicio from "./Inicio";
import Juegos from "./Juegos";
import Cabecera, { esVista, type Vista } from "./Menu";
import Probar from "./Probar";

const deLaRuta = (): Vista => {
  const h = location.hash.slice(1);
  return esVista(h) ? h : "inicio";
};

export default function App() {
  const [vista, setVista] = useState<Vista>(deLaRuta);
  // En Mando se mira el mando moviéndose: más a menudo.
  const e = useEstado(vista === "mando" ? 50 : 250);
  // Cada pantalla, un paso del historial: el botón «atrás» del ratón vuelve a la anterior.
  const ver = (v: Vista) => {
    if (v !== deLaRuta()) history.pushState(null, "", `#${v}`);
    setVista(v);
    scrollTo(0, 0);
  };
  useEffect(() => {
    const alVolver = () => setVista(deLaRuta());
    addEventListener("popstate", alVolver);
    return () => removeEventListener("popstate", alVolver);
  }, []);
  const va = e?.vivo.belt?.phase === "running" ? e.motor.real : undefined;
  return (
    <>
      <Cabecera vista={vista} ver={ver} e={e} />
      <main>
        {e && vista === "inicio" && <Inicio e={e} ver={ver} />}
        {e && vista === "juegos" && <Juegos abierto={e.vivo.abierto} va={va} steam={e.vivo.steam} />}
        {e && vista === "mando" && <Probar e={e} />}
        {vista === "ajustes" && <Ajustes steam={!!e?.vivo.steam} />}
      </main>
    </>
  );
}
