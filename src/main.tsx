import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./i18n";

async function bootstrap() {
  // Outside Tauri (a regular browser during development), a mock core is used.
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    await import("./dev/mockCore");
  }
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}

bootstrap();
