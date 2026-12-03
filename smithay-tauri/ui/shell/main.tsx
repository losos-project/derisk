import { createRoot } from "react-dom/client";
import "../losos-ds/tokens.css";
import "../losos-ds/losos.css";
import "./shell.css";
import { App } from "./App.tsx";
import { Compositor, tauriTransport } from "../bindings/index.ts";

const root = document.getElementById("root");
if (root === null) throw new Error("index.html has no #root");
createRoot(root).render(<App compositor={new Compositor(tauriTransport())} />);
