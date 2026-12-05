/**
 * Entry of the meeting detection panel window (D64): `panel.html`, a small window of
 * its own that the core shows under the menu bar icon.
 */
import React from "react";
import ReactDOM from "react-dom/client";
import { DetectionPanel } from "./components/DetectionPanel";
import "./i18n";
import "./App.css";

async function bootstrap() {
  // Outside Tauri (a regular browser during development), a mock core is used.
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    await import("./dev/mockCore");
  }
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <DetectionPanel />
    </React.StrictMode>,
  );
}

bootstrap();
