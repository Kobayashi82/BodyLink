import { createRoot } from "react-dom/client";
import App from "./App";
import { vigilarAyudas } from "./ayudas";
import { consejos } from "./consejo";
import Panel from "./Panel";
import { ponTema, temaGuardado } from "./temas";
import "./styles.css";
import "./panel.css";

ponTema(temaGuardado());
// El panel es otra ventana: si el tema se cambia en la principal, también aquí.
addEventListener("storage", (e) => e.key === "tema" && ponTema(e.newValue));
consejos();
vigilarAyudas();

createRoot(document.getElementById("root")!).render(location.hash === "#panel" ? <Panel /> : <App />);
