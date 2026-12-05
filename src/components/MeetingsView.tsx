import { open } from "@tauri-apps/plugin-dialog";
import { FileAudio } from "lucide-react";
import { useEffect, useState } from "react";
import { api, EVENTS } from "../api";
import { formatDateTime, formatDuration } from "../format";
import { useTauriEvent } from "../hooks";
import type { ImportProgressEvent, MeetingSummary } from "../types";

type Props = {
  onOpen: (id: string) => void;
};

export function MeetingsView({ onOpen }: Props) {
  const [meetings, setMeetings] = useState<MeetingSummary[] | null>(null);
  const [query, setQuery] = useState("");
  const [reloadKey, setReloadKey] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [importing, setImporting] = useState<ImportProgressEvent | null>(null);
  const [importError, setImportError] = useState<string | null>(null);

  useTauriEvent<ImportProgressEvent>(EVENTS.importProgress, (e) => {
    setImporting(e.stage === "done" || e.stage === "error" ? null : e);
    if (e.stage === "error") setImportError(e.error);
  });

  /** "Importar audio" (import audio, D39): a phone voice memo or any other recording becomes a meeting. */
  async function importAudio() {
    setImportError(null);
    try {
      const extensions = await api.importExtensions();
      const path = await open({ multiple: false, directory: false, filters: [{ name: "Audio", extensions }] });
      if (typeof path !== "string") return;
      setImporting({ file: path.split(/[\\/]/).pop() ?? path, stage: "decoding", progress: 0, meetingId: null, error: null });
      const id = await api.importAudio(path);
      setImporting(null);
      onOpen(id);
    } catch (e) {
      setImporting(null);
      setImportError(String(e));
    }
  }

  // Search after a short delay so we don't fire a search on every keystroke.
  useEffect(() => {
    let cancelled = false;
    const id = window.setTimeout(() => {
      api
        .listMeetings(query)
        .then((list) => !cancelled && setMeetings(list))
        .catch((e) => !cancelled && setError(String(e)));
    }, query ? 250 : 0);
    return () => {
      cancelled = true;
      window.clearTimeout(id);
    };
  }, [query, reloadKey]);

  useTauriEvent(EVENTS.meetingsChanged, () => setReloadKey((k) => k + 1));

  if (error) return <p className="error">{error}</p>;
  if (!meetings) return <p className="placeholder">Cargando…</p>;

  const empty = meetings.length === 0;

  return (
    <section className="panel">
      <div className="meetings-toolbar">
        {(!empty || query) && (
          <input
            type="search"
            placeholder="Buscar en títulos, notas y transcripciones…"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        )}
        <button
          className="with-icon"
          onClick={importAudio}
          disabled={importing !== null}
          title="Transcribe una grabación hecha con el móvil u otra app (m4a, mp3, wav…)"
        >
          <FileAudio size={16} aria-hidden />
          Importar audio
        </button>
      </div>
      {importing && (
        <div className="import-progress" role="status">
          <span>
            Importando «{importing.file}»…{" "}
            {importing.stage === "decoding" ? "leyendo el audio" : `transcribiendo ${Math.round(importing.progress * 100)} %`}
          </span>
          <progress value={importing.stage === "decoding" ? undefined : importing.progress} max={1} />
        </div>
      )}
      {importError && <p className="error">{importError}</p>}

      {empty ? (
        <p className="placeholder">
          {query
            ? "Ninguna reunión coincide con la búsqueda."
            : "Todavía no hay reuniones. Graba la primera desde Grabación o importa un audio."}
        </p>
      ) : (
        <ul className="meeting-list">
          {meetings.map((m) => (
            <li key={m.id}>
              <button className="meeting-item" onClick={() => onOpen(m.id)}>
                <span className="meeting-title">{m.title}</span>
                <span className="meeting-meta">
                  {formatDateTime(m.startedAt)} · {m.endedAt ? formatDuration(m.durationMs) : "en curso"} ·{" "}
                  {m.segmentCount} frases
                </span>
                {m.hasNotes && <span className="badge">Notas</span>}
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
