import { Copy, FileDown, FolderOpen, RefreshCw, Trash2 } from "lucide-react";
import { save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { api, EVENTS } from "../api";
import { formatBytes, formatDateTime, formatDuration, LANGUAGES } from "../format";
import { useTauriEvent } from "../hooks";
import type { ImportProgressEvent, MeetingDetail, NotesStatusEvent, Settings, SpeechModelInfo, TemplateInfo } from "../types";
import { ChipsInput } from "./ChipsInput";
import { Markdown } from "./Markdown";
import { QuestionsPanel } from "./QuestionsPanel";
import { TranscriptList } from "./TranscriptList";
import { VoicesPanel } from "./VoicesPanel";

type Props = {
  id: string;
  onBack: () => void;
  onOpenSettings: () => void;
};

type Tab = "notes" | "transcript" | "live" | "ask";

export function MeetingDetailView({ id, onBack, onOpenSettings }: Props) {
  const [detail, setDetail] = useState<MeetingDetail | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [tab, setTab] = useState<Tab>("notes");
  const [generating, setGenerating] = useState(false);
  const [editingTitle, setEditingTitle] = useState(false);
  const [title, setTitle] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [templates, setTemplates] = useState<TemplateInfo[]>([]);
  const [retranscribe, setRetranscribe] = useState(false);
  const [retranscribing, setRetranscribing] = useState<{ progress: number; model: string } | null>(null);
  const [peopleOpen, setPeopleOpen] = useState(false);
  const [confirmAudio, setConfirmAudio] = useState(false);
  const [exported, setExported] = useState(false);

  function load() {
    api
      .getMeeting(id)
      .then((d) => {
        setDetail(d);
        setTitle(d.meta.title);
      })
      .catch((e) => setError(String(e)));
  }

  useEffect(() => {
    load();
    api.getSettings().then(setSettings);
    api.listTemplates().then(setTemplates).catch(() => undefined);
  }, [id]);

  async function chooseTemplate(template: string) {
    if (!detail || !settings) return;
    const value = template === settings.defaultTemplate ? null : template;
    try {
      const meta = await api.setMeetingTemplate(id, value);
      setDetail((d) => (d ? { ...d, meta } : d));
    } catch (e) {
      setError(String(e));
    }
  }

  useTauriEvent<NotesStatusEvent>(EVENTS.notesStatus, (e) => {
    if (e.meetingId !== id) return;
    setGenerating(e.status === "generating");
    if (e.status === "error") setError(e.error);
    if (e.status === "ready") {
      setError(null);
      load();
    }
  });
  useTauriEvent<ImportProgressEvent>(EVENTS.retranscribeProgress, (e) => {
    if (e.meetingId === id && e.stage === "transcribing") setRetranscribing({ progress: e.progress, model: e.file });
  });
  useTauriEvent(EVENTS.meetingsChanged, () => {
    if (!editingTitle) load();
  });

  async function generate() {
    setError(null);
    setGenerating(true);
    setTab("notes");
    try {
      await api.generateNotes(id);
      load();
    } catch (e) {
      setError(String(e));
    } finally {
      setGenerating(false);
    }
  }

  async function saveTitle() {
    setEditingTitle(false);
    if (!detail || title.trim() === detail.meta.title) return;
    try {
      await api.renameMeeting(id, title);
      load();
    } catch (e) {
      setError(String(e));
      setTitle(detail.meta.title);
    }
  }

  async function saveParticipants(participants: string[]) {
    if (!detail) return;
    setDetail({ ...detail, meta: { ...detail.meta, participants } });
    try {
      const meta = await api.setParticipants(id, participants);
      setDetail((d) => (d ? { ...d, meta } : d));
    } catch (e) {
      setError(String(e));
    }
  }

  async function exportMarkdown() {
    if (!detail) return;
    const date = detail.meta.startedAt.slice(0, 10);
    const name = `${date} ${detail.meta.title}`.replace(/[\\/:*?"<>|]/g, "-").slice(0, 120);
    try {
      const path = await save({ defaultPath: `${name}.md`, filters: [{ name: "Markdown", extensions: ["md"] }] });
      if (!path) return;
      await api.exportMeeting(id, path);
      setExported(true);
      window.setTimeout(() => setExported(false), 2000);
    } catch (e) {
      setError(String(e));
    }
  }

  async function removeAudio() {
    if (!confirmAudio) {
      setConfirmAudio(true);
      window.setTimeout(() => setConfirmAudio(false), 4000);
      return;
    }
    setConfirmAudio(false);
    try {
      await api.deleteMeetingAudio(id);
      load();
    } catch (e) {
      setError(String(e));
    }
  }

  async function remove() {
    if (!confirmDelete) {
      setConfirmDelete(true);
      window.setTimeout(() => setConfirmDelete(false), 4000);
      return;
    }
    try {
      await api.deleteMeeting(id);
      onBack();
    } catch (e) {
      setError(String(e));
      setConfirmDelete(false);
    }
  }

  async function copyNotes() {
    if (!detail?.notes) return;
    await navigator.clipboard.writeText(detail.notes);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1500);
  }

  if (!detail) {
    return (
      <section className="panel">
        <button className="link" onClick={onBack}>← Reuniones</button>
        {error ? <p className="error">{error}</p> : <p className="placeholder">Cargando…</p>}
      </section>
    );
  }

  const noProvider = settings !== null && !settings.notesEnabled;
  // With "Automática" (automatic), the template the AI picked for the current notes (D36).
  const currentTemplate = settings ? (detail.meta.template ?? settings.defaultTemplate) : null;
  const chosenTemplate =
    currentTemplate === "automatica" && detail.notes && detail.meta.templateUsed
      ? templates.find((t) => t.id === detail.meta.templateUsed)?.name
      : undefined;
  const voices = new Set(detail.segments.filter((s) => s.speaker != null).map((s) => s.speaker)).size;
  const unnamed = [...new Set(detail.segments.map((s) => s.speaker).filter((s) => s != null))].filter(
    (s) => !detail.meta.speakerNames[String(s)],
  ).length;
  const suggested = Object.keys(detail.meta.speakerSuggestions ?? {}).filter(
    (n) => !detail.meta.speakerNames[n],
  ).length;
  const peopleSummary =
    [
      detail.meta.participants.length
        ? `${detail.meta.participants.length} participante${detail.meta.participants.length === 1 ? "" : "s"}`
        : "Sin participantes",
      voices ? `${voices} voces${unnamed ? ` (${unnamed} sin nombre)` : ""}` : null,
      suggested ? `${suggested} nombre${suggested === 1 ? "" : "s"} sugerido${suggested === 1 ? "" : "s"}` : null,
    ]
      .filter(Boolean)
      .join(" · ");
  const visibleSegments = detail.segments.filter((s) => !s.echo).length;

  return (
    <section className="panel">
      <div className="detail-top">
        <button className="link" onClick={onBack}>← Reuniones</button>
        <div className="icon-actions">
          {detail.notes && (
            <button className="icon-button" onClick={copyNotes} aria-label={copied ? "Copiadas" : "Copiar notas"} title="Copiar notas">
              <Copy size={16} aria-hidden />
            </button>
          )}
          <button
            className="icon-button"
            onClick={exportMarkdown}
            aria-label={exported ? "Exportada" : "Exportar"}
            title="Exportar a Markdown (notas y transcripción), por ejemplo a Obsidian"
          >
            <FileDown size={16} aria-hidden />
          </button>
          <button
            className={retranscribe ? "icon-button active" : "icon-button"}
            onClick={() => setRetranscribe((r) => !r)}
            disabled={detail.audioBytes === 0 || retranscribing !== null}
            aria-label="Volver a transcribir"
            title={detail.audioBytes === 0 ? "Sin audio no se puede volver a transcribir" : "Volver a transcribir con otro modelo o idioma"}
          >
            <RefreshCw size={16} aria-hidden />
          </button>
          <button
            className="icon-button"
            onClick={() => api.openMeetingFolder(id)}
            aria-label="Abrir carpeta"
            title="Abrir la carpeta de la reunión"
          >
            <FolderOpen size={16} aria-hidden />
          </button>
          <button
            className={confirmDelete ? "icon-button danger-outline with-text" : "icon-button"}
            onClick={remove}
            aria-label={confirmDelete ? "Sí, borrar" : "Borrar"}
            title="Mueve la reunión (audio, transcripción y notas) a la Papelera"
          >
            <Trash2 size={16} aria-hidden />
            {confirmDelete && <span>Sí, borrar</span>}
          </button>
        </div>
      </div>

      <div className="detail-header">
        {editingTitle ? (
          <input
            className="title-input"
            aria-label="Título"
            value={title}
            autoFocus
            onChange={(e) => setTitle(e.target.value)}
            onBlur={saveTitle}
            onKeyDown={(e) => {
              if (e.key === "Enter") saveTitle();
              if (e.key === "Escape") {
                setTitle(detail.meta.title);
                setEditingTitle(false);
              }
            }}
          />
        ) : (
          <h2 className="editable" title="Haz clic para cambiar el título" onClick={() => setEditingTitle(true)}>
            {detail.meta.title}
          </h2>
        )}
        <span className="meeting-meta">
          {formatDateTime(detail.meta.startedAt)} ·{" "}
          {detail.meta.endedAt ? formatDuration(detail.meta.durationMs) : "en curso"} · {visibleSegments} frases ·{" "}
          {detail.audioBytes > 0 ? (
            <>
              audio {formatBytes(detail.audioBytes)}{" "}
              <button
                className="link inline"
                onClick={removeAudio}
                title="Manda el audio a la Papelera; la transcripción y las notas se conservan"
              >
                {confirmAudio ? "¿seguro? sí, borrar" : "(borrar)"}
              </button>
            </>
          ) : (
            "sin audio"
          )}
        </span>
      </div>

      {retranscribe && (
        <RetranscribePanel
          onCancel={() => setRetranscribe(false)}
          onStart={async (model, language) => {
            setRetranscribe(false);
            setError(null);
            setRetranscribing({ progress: 0, model: "" });
            try {
              await api.retranscribeMeeting(id, model, language || null);
              setTab("transcript");
              load();
            } catch (e) {
              setError(String(e));
            } finally {
              setRetranscribing(null);
            }
          }}
        />
      )}
      {retranscribing && (
        <div className="import-progress" role="status">
          <span>
            Transcribiendo de nuevo{retranscribing.model ? ` con ${retranscribing.model}` : ""}…{" "}
            {Math.round(retranscribing.progress * 100)} %
          </span>
          <progress value={retranscribing.progress} max={1} />
        </div>
      )}

      <details className="people" open={peopleOpen} onToggle={(e) => setPeopleOpen(e.currentTarget.open)}>
        <summary>{peopleSummary}</summary>
        <ChipsInput
          id="participantes"
          label="Participantes"
          values={detail.meta.participants}
          onChange={saveParticipants}
          placeholder="Quién estaba en la reunión"
          help={
            detail.notes
              ? "Las notas usan sus nombres cuando el contexto deja claro quién habla. Regenera las notas para aplicarlos."
              : "Las notas usarán sus nombres cuando el contexto deje claro quién habla."
          }
        />

        <VoicesPanel
          meetingId={id}
          segments={detail.segments}
          meta={detail.meta}
          onMetaChange={(meta) => setDetail((d) => (d ? { ...d, meta } : d))}
          onDiarized={load}
        />
      </details>

      <div className="actions">
        {templates.length > 0 && settings && (
          <select
            aria-label="Plantilla de las notas"
            value={detail.meta.template ?? settings.defaultTemplate}
            onChange={(e) => chooseTemplate(e.target.value)}
            disabled={noProvider}
          >
            {templates.map((t) => (
              <option key={t.id} value={t.id}>
                {t.id === "automatica" && chosenTemplate ? `Automática (${chosenTemplate})` : t.name}
              </option>
            ))}
          </select>
        )}
        <button
          className="primary"
          onClick={generate}
          disabled={generating || noProvider || visibleSegments === 0}
          title={noProvider ? "Activa las notas con IA en Ajustes" : undefined}
        >
          {generating ? "Generando notas…" : detail.notes ? "Regenerar notas" : "Generar notas"}
        </button>
      </div>
      {noProvider && (
        <p className="placeholder">
          Para generar notas, activa las notas con IA en{" "}
          <button className="link inline" onClick={onOpenSettings}>Ajustes</button>.
        </p>
      )}
      {error && <p className="error">{error}</p>}

      <nav className="subtabs">
        <button className={tab === "notes" ? "tab active" : "tab"} onClick={() => setTab("notes")}>
          Notas
        </button>
        <button className={tab === "transcript" ? "tab active" : "tab"} onClick={() => setTab("transcript")}>
          Transcripción
        </button>
        {detail.liveNotes && (
          <button className={tab === "live" ? "tab active" : "tab"} onClick={() => setTab("live")}>
            Notas en vivo
          </button>
        )}
        <button className={tab === "ask" ? "tab active" : "tab"} onClick={() => setTab("ask")}>
          Preguntar
        </button>
      </nav>

      <div className="transcript">
        {tab === "notes" &&
          (detail.notes ? (
            <Markdown text={detail.notes} />
          ) : (
            <p className="placeholder">
              {generating ? "Generando notas…" : "Esta reunión todavía no tiene notas."}
            </p>
          ))}
        {tab === "transcript" && (
          <TranscriptList
            segments={detail.segments}
            speakerNames={detail.meta.speakerNames}
            emptyText="No se transcribió ninguna frase."
          />
        )}
        {tab === "live" && detail.liveNotes && <Markdown text={detail.liveNotes} />}
        {tab === "ask" && (
          <QuestionsPanel meetingId={id} disabled={noProvider} onOpenSettings={onOpenSettings} />
        )}
      </div>
    </section>
  );
}

/** Picks the model and language to re-transcribe the meeting with (D40). */
function RetranscribePanel({
  onStart,
  onCancel,
}: {
  onStart: (model: string, language: string) => void;
  onCancel: () => void;
}) {
  const [models, setModels] = useState<SpeechModelInfo[]>([]);
  const [model, setModel] = useState("");
  const [language, setLanguage] = useState("");

  useEffect(() => {
    Promise.all([api.listSpeechModels(), api.getSettings()])
      .then(([list, settings]) => {
        const usable = list.filter((m) => m.downloaded && m.available);
        setModels(usable);
        setModel(usable.find((m) => m.id === settings.speechModel)?.id ?? usable[0]?.id ?? "");
        setLanguage(settings.transcriptionLanguage);
      })
      .catch(() => undefined);
  }, []);

  const chosen = models.find((m) => m.id === model);
  return (
    <div className="retranscribe-panel">
      <div className="retranscribe-controls">
        <span>Volver a transcribir con</span>
        <select aria-label="Modelo para volver a transcribir" value={model} onChange={(e) => setModel(e.target.value)}>
          {models.map((m) => (
            <option key={m.id} value={m.id}>
              {m.name}
            </option>
          ))}
        </select>
        {chosen?.engine === "whisper" && (
          <select aria-label="Idioma de la reunión" value={language} onChange={(e) => setLanguage(e.target.value)}>
            <option value="">Idioma automático</option>
            {LANGUAGES.map((l) => (
              <option key={l.code} value={l.code}>
                {l.name}
              </option>
            ))}
          </select>
        )}
        <button className="primary" disabled={!model} onClick={() => onStart(model, chosen?.engine === "whisper" ? language : "")}>
          Transcribir
        </button>
        <button onClick={onCancel}>Cancelar</button>
      </div>
      <span className="help">
        La transcripción anterior se guarda aparte. Después se vuelven a separar las voces y, si las notas automáticas están
        activadas, se regeneran. Para más modelos, ve a Modelos.
      </span>
    </div>
  );
}
