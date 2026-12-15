import { createRoot } from "react-dom/client";
import App from "./App";
import Panel from "./Panel";
import "./styles.css";
import "./panel.css";

createRoot(document.getElementById("root")!).render(location.hash === "#panel" ? <Panel /> : <App />);
