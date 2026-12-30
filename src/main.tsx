import "@noah/ui/ui.css";
import "./styles.css";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { TrayCard } from "./tray/TrayCard";

createRoot(document.getElementById("root") as HTMLElement).render(
  <StrictMode>
    {getCurrentWindow().label === "card" ? <TrayCard /> : <App />}
  </StrictMode>,
);
