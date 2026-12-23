import { Cpu, Info, ListVideo, Mic, Settings as SettingsIcon, StickyNote } from "lucide-react";
import { type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "./api";
import icono from "./assets/icon.png";
import { AboutView } from "./components/AboutView";
import { MeetingDetailView } from "./components/MeetingDetailView";
import { MeetingsView } from "./components/MeetingsView";
import { ModelsView } from "./components/ModelsView";
import { RecordingView } from "./components/RecordingView";
import { SettingsView } from "./components/settings/SettingsView";
import { SetupWizard } from "./components/setup/SetupWizard";
import { useTauriEvent } from "./hooks";
import { applyLanguage, effectiveLanguage } from "./i18n";
import type { AppInfo, ModelStatus, NavigateEvent, RecordingStatus, SpeechModelInfo } from "./types";
import "./App.css";

type View = "recording" | "meetings" | "notes" | "models" | "settings" | "about";

const SECTIONS: {
  id: View;
  label: "nav.recording" | "nav.transcripts" | "nav.notes" | "nav.models" | "nav.settings" | "nav.about";
  icon: ReactNode;
}[] = [
  { id: "recording", label: "nav.recording", icon: <Mic size={18} /> },
  // "meetings" in the code and on disk; "Transcripts" in the UI, which also holds imported audio (D48, D49).
  { id: "meetings", label: "nav.transcripts", icon: <ListVideo size={18} /> },
  // Quick notes (D59): meetings of kind `note`, in their own list.
  { id: "notes", label: "nav.notes", icon: <StickyNote size={18} /> },
  { id: "models", label: "nav.models", icon: <Cpu size={18} /> },
  { id: "settings", label: "nav.settings", icon: <SettingsIcon size={18} /> },
  { id: "about", label: "nav.about", icon: <Info size={18} /> },
];

/** Window with a sidebar and a status bar, modeled on Handy (D46). */
function App() {
  const { t } = useTranslation();
  const [view, setView] = useState<View>("recording");
  const [openMeeting, setOpenMeeting] = useState<string | null>(null);
  const [openNote, setOpenNote] = useState<string | null>(null);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [model, setModel] = useState<ModelStatus | null>(null);
  const [speechModel, setSpeechModel] = useState<SpeechModelInfo | null>(null);
  const [recording, setRecording] = useState(false);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [setupDone, setSetupDone] = useState<boolean | null>(null);

  /** Transcription model in use, for the status bar (D40). */
  function refreshModel() {
    api.getModelStatus().then(setModel).catch(() => undefined);
    Promise.all([api.getSettings(), api.listSpeechModels()])
      .then(([s, list]) => setSpeechModel(list.find((m) => m.id === s.speechModel) ?? list[0] ?? null))
      .catch(() => undefined);
  }

  useEffect(() => {
    api.getAppInfo().then(setInfo).catch(() => undefined);
    // The language chosen in Settings, or the system's (D48).
    Promise.all([api.getAppInfo(), api.getSettings()])
      .then(([i, s]) => {
        applyLanguage(effectiveLanguage(s.appLanguage, i.systemLanguage));
        setSetupDone(s.setupDone);
      })
      .catch(() => undefined);
    refreshModel();
    api
      .getRecordingStatus()
      .then((s) => setRecording(s.state === "recording"))
      .catch(() => undefined);
  }, []);

  useTauriEvent<string>(EVENTS.appWarning, (message) => {
    setWarnings((list) => (list.includes(message) ? list : [...list, message].slice(-3)));
  });
  useTauriEvent<RecordingStatus>(EVENTS.recordingState, (s) => setRecording(s.state === "recording"));
  // When the engine changes state (for example, after downloading the model).
  useTauriEvent(EVENTS.engineStatus, refreshModel);

  function go(next: View) {
    setView(next);
    if (next === "meetings") setOpenMeeting(null);
    if (next === "notes") setOpenNote(null);
  }

  function showMeeting(id: string) {
    setOpenMeeting(id);
    setView("meetings");
  }

  function showNote(id: string) {
    setOpenNote(id);
    setView("notes");
  }

  // From the menu bar icon menu: "Settings…", "See all" or a recent transcript or note.
  useTauriEvent<NavigateEvent>(EVENTS.navigate, (e) => {
    if (e.view === "settings") setView("settings");
    if (e.view === "meetings") go("meetings");
    if (e.view === "meeting" && e.meetingId) showMeeting(e.meetingId);
    if (e.view === "notes") go("notes");
    if (e.view === "note" && e.meetingId) showNote(e.meetingId);
  });

  if (setupDone === false) {
    return (
      <SetupWizard
        info={info}
        onDone={() => {
          setSetupDone(true);
          refreshModel();
        }}
      />
    );
  }

  return (
    <div className="app">
      <aside className="sidebar">
        <div className="brand">
          <img src={icono} alt="" width={28} height={28} />
          <span>Nokoe</span>
        </div>
        <nav aria-label={t("nav.sections")}>
          {SECTIONS.map((s) => (
            <button
              key={s.id}
              className={view === s.id ? "nav-item active" : "nav-item"}
              aria-current={view === s.id ? "page" : undefined}
              title={t(s.label)}
              onClick={() => go(s.id)}
            >
              {s.icon}
              <span className="nav-label">{t(s.label)}</span>
              {s.id === "recording" && recording && <span className="rec-dot" aria-label={t("nav.recordingNow")} />}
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
                <button aria-label={t("common.close")} onClick={() => setWarnings((l) => l.filter((x) => x !== w))}>
                  ×
                </button>
              </div>
            ))}
          </div>
        )}

        <div className="content">
          {/* The recording view stays mounted so the live transcript is not lost. */}
          <div className="view" hidden={view !== "recording"}>
            <RecordingView info={info} onOpenMeeting={showMeeting} onOpenNote={showNote} />
          </div>
          {view === "meetings" &&
            (openMeeting ? (
              // The key gives each transcript a view of its own: the tray's menu can go from
              // one to another, and what the first was waiting for must not land in the second.
              <MeetingDetailView
                key={openMeeting}
                id={openMeeting}
                onBack={() => setOpenMeeting(null)}
                onOpenSettings={() => setView("settings")}
              />
            ) : (
              <MeetingsView
                onOpen={setOpenMeeting}
                quickNoteShortcut={info?.quickNoteShortcut}
                onRecord={() => go("recording")}
                onShowNotes={() => go("notes")}
                platform={info?.platform}
              />
            ))}
          {view === "notes" &&
            (openNote ? (
              <MeetingDetailView
                key={openNote}
                id={openNote}
                onBack={() => setOpenNote(null)}
                onOpenSettings={() => setView("settings")}
              />
            ) : (
              <MeetingsView section="notes" onOpen={setOpenNote} quickNoteShortcut={info?.quickNoteShortcut} />
            ))}
          {view === "models" && <ModelsView />}
          {view === "settings" && <SettingsView />}
          {view === "about" && <AboutView info={info} />}
        </div>

        <footer className="statusbar">
          <button className="model-status" onClick={() => setView("models")} title={t("statusbar.modelTitle")}>
            <span className={model?.ready ? "dot ok" : "dot pending"} />
            {model === null ? "…" : model.ready ? (speechModel?.name ?? "Parakeet v3") : t("statusbar.modelMissing")}
          </button>
          <span>{info ? `v${info.version}` : ""}</span>
        </footer>
      </div>
    </div>
  );
}

export default App;
