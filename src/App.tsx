import { Info, ListVideo, Mic, Settings as SettingsIcon } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";
import { api, EVENTS } from "./api";
import icono from "./assets/icono.png";
import { AboutView } from "./components/AboutView";
import { MeetingDetailView } from "./components/MeetingDetailView";
import { MeetingsView } from "./components/MeetingsView";
import { RecordingView } from "./components/RecordingView";
import { SettingsView } from "./components/settings/SettingsView";
import { useTauriEvent } from "./hooks";
import type { AppInfo, ModelStatus, NavigateEvent, RecordingStatus } from "./types";
import "./App.css";

type View = "recording" | "meetings" | "settings" | "about";

const SECTIONS: { id: View; label: string; icon: ReactNode }[] = [
  { id: "recording", label: "Grabación", icon: <Mic size={18} /> },
  { id: "meetings", label: "Reuniones", icon: <ListVideo size={18} /> },
  { id: "settings", label: "Ajustes", icon: <SettingsIcon size={18} /> },
  { id: "about", label: "Acerca de", icon: <Info size={18} /> },
];

/** Ventana con barra lateral y barra inferior, tomando como referencia Handy (D46). */
function App() {
  const [view, setView] = useState<View>("recording");
  const [openMeeting, setOpenMeeting] = useState<string | null>(null);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [model, setModel] = useState<ModelStatus | null>(null);
  const [recording, setRecording] = useState(false);
  const [warnings, setWarnings] = useState<string[]>([]);

  useEffect(() => {
    api.getAppInfo().then(setInfo).catch(() => undefined);
    api.getModelStatus().then(setModel).catch(() => undefined);
    api
      .getRecordingStatus()
      .then((s) => setRecording(s.state === "recording"))
      .catch(() => undefined);
  }, []);

  useTauriEvent<string>(EVENTS.appWarning, (message) => {
    setWarnings((list) => (list.includes(message) ? list : [...list, message].slice(-3)));
  });
  useTauriEvent<RecordingStatus>(EVENTS.recordingState, (s) => setRecording(s.state === "recording"));
  // Cuando el motor cambia de estado (por ejemplo, tras descargar el modelo).
  useTauriEvent(EVENTS.engineStatus, () => api.getModelStatus().then(setModel).catch(() => undefined));

  function go(next: View) {
    setView(next);
    if (next === "meetings") setOpenMeeting(null);
  }

  function showMeeting(id: string) {
    setOpenMeeting(id);
    setView("meetings");
  }

  // Desde el menú del icono: «Ajustes…», «Ver todas» o una reunión reciente.
  useTauriEvent<NavigateEvent>(EVENTS.navigate, (e) => {
    if (e.view === "settings") setView("settings");
    if (e.view === "meetings") go("meetings");
    if (e.view === "meeting" && e.meetingId) showMeeting(e.meetingId);
  });

  return (
    <div className="app">
      <aside className="sidebar">
        <div className="brand">
          <img src={icono} alt="" width={28} height={28} />
          <span>meeting-notes</span>
        </div>
        <nav aria-label="Secciones">
          {SECTIONS.map((s) => (
            <button
              key={s.id}
              className={view === s.id ? "nav-item active" : "nav-item"}
              aria-current={view === s.id ? "page" : undefined}
              title={s.label}
              onClick={() => go(s.id)}
            >
              {s.icon}
              <span className="nav-label">{s.label}</span>
              {s.id === "recording" && recording && <span className="rec-dot" aria-label="Grabando" />}
            </button>
          ))}
        </nav>
      </aside>

      <div className="main">
        {warnings.length > 0 && (
          <div className="toasts">
            {warnings.map((w) => (
              <div key={w} className="toast">
                <span>{w}</span>
                <button aria-label="Cerrar" onClick={() => setWarnings((l) => l.filter((x) => x !== w))}>
                  ×
                </button>
              </div>
            ))}
          </div>
        )}

        <div className="content">
          {/* La vista de grabación se mantiene montada para no perder la transcripción en vivo. */}
          <div className="view" hidden={view !== "recording"}>
            <RecordingView info={info} onOpenMeeting={showMeeting} />
          </div>
          {view === "meetings" &&
            (openMeeting ? (
              <MeetingDetailView
                id={openMeeting}
                onBack={() => setOpenMeeting(null)}
                onOpenSettings={() => setView("settings")}
              />
            ) : (
              <MeetingsView onOpen={setOpenMeeting} />
            ))}
          {view === "settings" && <SettingsView />}
          {view === "about" && <AboutView info={info} />}
        </div>

        <footer className="statusbar">
          <button
            className="model-status"
            onClick={() => setView("settings")}
            title="Modelo de transcripción (Ajustes)"
          >
            <span className={model?.ready ? "dot ok" : "dot pending"} />
            {model === null ? "…" : model.ready ? "Parakeet v3" : "Falta el modelo"}
          </button>
          <span>{info ? `v${info.version}` : ""}</span>
        </footer>
      </div>
    </div>
  );
}

export default App;
