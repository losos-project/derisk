import { createRoot } from "react-dom/client";
import "../losos-ds/tokens.css";
import "../losos-ds/losos.css";
import "./topbar.css";
import { Chrome } from "./Chrome.tsx";

const root = document.getElementById("root");
if (root === null) throw new Error("index.html has no #root");
createRoot(root).render(<Chrome />);
