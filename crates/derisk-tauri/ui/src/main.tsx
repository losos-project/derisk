import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../vendor/losos-ds/tokens.css";
import "../vendor/losos-ds/losos.css";
import "./frame.css";
import { App } from "./App.tsx";
import * as api from "./api.ts";
import { listenForIcons } from "./icons.ts";
import { applyTheme } from "./theme.ts";

async function start(): Promise<void> {
  if (api.inTauri()) {
    try {
      applyTheme(await api.theme());
    } catch {
      // Without the theme the losos-ds defaults stand.
    }
    listenForIcons();
  }
  const root = document.getElementById("root");
  if (root !== null) {
    createRoot(root).render(
      <StrictMode>
        <App />
      </StrictMode>,
    );
  }
}

void start();
