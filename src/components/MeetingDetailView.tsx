import { useEffect, useState } from "react";
import { api, EVENTS } from "../api";
import { formatDateTime, formatDuration } from "../format";
import { useTauriEvent } from "../hooks";
import type { MeetingDetail, NotesStatusEvent, Settings } from "../types";
import { Markdown } from "./Markdown";
import { TranscriptList } from "./TranscriptList";

type Props = {
  id: string;
  onBack: () => void;
  onOpenSettings: () => void;
};

type Tab = "notes" | "transcript" | "live";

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
  }, [id]);

  useTauriEvent<NotesStatusEvent>(EVENTS.notesStatus, (e) => {
    if (e.meetingId !== id) return;
    setGenerating(e.status === "generating");
    if (e.status === "error") setError(e.error);
    if (e.status === "ready") {
      setError(null);
      load();
    }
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
  const visibleSegments = detail.segments.filter((s) => !s.echo).length;

  return (
    <section className="panel">
      <button className="link" onClick={onBack}>← Reuniones</button>

      <div className="detail-header">
        {editingTitle ? (
          <input
            className="title-input"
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
          {detail.meta.endedAt ? formatDuration(detail.meta.durationMs) : "en curso"} · {visibleSegments} frases
        </span>
      </div>

      <div className="actions">
        <button
          className="primary"
          onClick={generate}
          disabled={generating || noProvider || visibleSegments === 0}
          title={noProvider ? "Activa las notas con IA en Ajustes" : undefined}
        >
          {generating ? "Generando notas…" : detail.notes ? "Regenerar notas" : "Generar notas"}
        </button>
        {detail.notes && <button onClick={copyNotes}>{copied ? "Copiadas" : "Copiar notas"}</button>}
        <button onClick={() => api.openMeetingFolder(id)}>Abrir carpeta</button>
        <button
          className={confirmDelete ? "danger-outline" : undefined}
          onClick={remove}
          title="Mueve la reunión (audio, transcripción y notas) a la Papelera"
        >
          {confirmDelete ? "Sí, borrar" : "Borrar"}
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
          <TranscriptList segments={detail.segments} emptyText="No se transcribió ninguna frase." />
        )}
        {tab === "live" && detail.liveNotes && <Markdown text={detail.liveNotes} />}
      </div>
    </section>
  );
}
