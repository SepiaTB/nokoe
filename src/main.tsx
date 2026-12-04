import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";

async function bootstrap() {
  // Fuera de Tauri (navegador normal en desarrollo) se usa un núcleo simulado.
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
