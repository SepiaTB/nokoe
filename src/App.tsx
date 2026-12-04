import { useEffect, useState } from "react";
import { api, EVENTS } from "./api";
import { MeetingDetailView } from "./components/MeetingDetailView";
import { MeetingsView } from "./components/MeetingsView";
import { RecordingView } from "./components/RecordingView";
import { SettingsView } from "./components/settings/SettingsView";
import { useTauriEvent } from "./hooks";
import type { AppInfo, NavigateEvent } from "./types";
import "./App.css";

type View = "recording" | "meetings" | "settings";

function App() {
  const [view, setView] = useState<View>("recording");
  const [openMeeting, setOpenMeeting] = useState<string | null>(null);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [warnings, setWarnings] = useState<string[]>([]);

  useEffect(() => {
    api.getAppInfo().then(setInfo).catch(() => undefined);
  }, []);

  useTauriEvent<string>(EVENTS.appWarning, (message) => {
    setWarnings((list) => (list.includes(message) ? list : [...list, message].slice(-3)));
  });

  function showMeeting(id: string) {
    setOpenMeeting(id);
    setView("meetings");
  }

  // Desde el menú del icono: «Ajustes…», «Ver todas» o una reunión reciente.
  useTauriEvent<NavigateEvent>(EVENTS.navigate, (e) => {
    if (e.view === "settings") setView("settings");
    if (e.view === "meetings") {
      setOpenMeeting(null);
      setView("meetings");
    }
    if (e.view === "meeting" && e.meetingId) showMeeting(e.meetingId);
  });

  const tabs: { id: View; label: string }[] = [
    { id: "recording", label: "Grabación" },
    { id: "meetings", label: "Reuniones" },
    { id: "settings", label: "Ajustes" },
  ];

  return (
    <main className="app">
      <header>
        <h1>meeting-notes</h1>
        <nav>
          {tabs.map((t) => (
            <button
              key={t.id}
              className={view === t.id ? "tab active" : "tab"}
              onClick={() => {
                setView(t.id);
                if (t.id === "meetings") setOpenMeeting(null);
              }}
            >
              {t.label}
            </button>
          ))}
        </nav>
      </header>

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
      {view === "settings" && <SettingsView info={info} />}

      <footer>
        {info ? `v${info.version} · ${info.recordShortcut} graba · ${info.toggleShortcut} muestra u oculta esta ventana` : ""}
      </footer>
    </main>
  );
}

export default App;
