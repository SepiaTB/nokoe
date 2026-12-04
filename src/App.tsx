import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { RecordingView } from "./components/RecordingView";
import { SettingsView } from "./components/SettingsView";
import type { AppInfo } from "./types";
import "./App.css";

type View = "recording" | "settings";

function App() {
  const [view, setView] = useState<View>("recording");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<AppInfo>("get_app_info")
      .then(setInfo)
      .catch((e) => setError(String(e)));
  }, []);

  return (
    <main className="app">
      <header>
        <h1>meeting-notes</h1>
        <nav>
          <button
            className={view === "recording" ? "tab active" : "tab"}
            onClick={() => setView("recording")}
          >
            Grabación
          </button>
          <button
            className={view === "settings" ? "tab active" : "tab"}
            onClick={() => setView("settings")}
          >
            Ajustes
          </button>
        </nav>
      </header>

      {view === "recording" ? <RecordingView /> : <SettingsView info={info} />}

      <footer>
        {error
          ? `Sin conexión con el núcleo: ${error}`
          : info
            ? `v${info.version} · ${info.toggleShortcut} muestra u oculta esta ventana`
            : "Conectando con el núcleo…"}
      </footer>
    </main>
  );
}

export default App;
