import { open } from "@tauri-apps/plugin-dialog";
import { FileAudio } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { formatDateTime, formatDuration, formatPercent } from "../format";
import { useTauriEvent } from "../hooks";
import type { ImportProgressEvent, MeetingSummary } from "../types";
import { QuickNoteControl } from "./QuickNoteControl";

type Props = {
  onOpen: (id: string) => void;
  /** Which list: the recordings and imported audio, or the quick notes (D58). Transcripts by default. */
  section?: "transcripts" | "notes";
  /** Shortcut of the quick note, for the button's tooltip. */
  quickNoteShortcut?: string;
};

/**
 * The "Transcripts" list (recordings and imported audio) or the "Notes" list (quick
 * notes). Both are meetings in the code and on disk (D49); they are told apart by their
 * kind (D58).
 */
export function MeetingsView({ onOpen, section = "transcripts", quickNoteShortcut }: Props) {
  const { t } = useTranslation();
  const [meetings, setMeetings] = useState<MeetingSummary[] | null>(null);
  const [query, setQuery] = useState("");
  const [reloadKey, setReloadKey] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [importing, setImporting] = useState<ImportProgressEvent | null>(null);
  const [importError, setImportError] = useState<string | null>(null);
  const notes = section === "notes";

  useTauriEvent<ImportProgressEvent>(EVENTS.importProgress, (e) => {
    setImporting(e.stage === "done" || e.stage === "error" ? null : e);
    if (e.stage === "error") setImportError(e.error);
  });

  /** "Import audio" (D39): a phone voice memo or any other recording becomes a transcript. */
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
  if (!meetings) return <p className="placeholder">{t("common.loading")}</p>;

  const shown = meetings.filter((m) => (m.kind === "note") === notes);
  const empty = shown.length === 0;

  return (
    <section className="panel">
      <div className="meetings-toolbar">
        {(!empty || query) && (
          <input
            type="search"
            placeholder={notes ? t("notes.search") : t("transcripts.search")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        )}
        {notes ? (
          <QuickNoteControl shortcut={quickNoteShortcut} onError={setImportError} />
        ) : (
          <button
            className="with-icon"
            onClick={importAudio}
            disabled={importing !== null}
            title={t("transcripts.importTitle")}
          >
            <FileAudio size={16} aria-hidden />
            {t("transcripts.import")}
          </button>
        )}
      </div>
      {importing && (
        <div className="import-progress" role="status">
          <span>
            {t("transcripts.importing", { file: importing.file })}{" "}
            {importing.stage === "decoding"
              ? t("transcripts.decoding")
              : t("transcripts.transcribing", { percent: formatPercent(importing.progress) })}
          </span>
          <progress value={importing.stage === "decoding" ? undefined : importing.progress} max={1} />
        </div>
      )}
      {importError && <p className="error">{importError}</p>}

      {empty ? (
        <p className="placeholder">
          {query
            ? notes
              ? t("notes.noMatch")
              : t("transcripts.noMatch")
            : notes
              ? t("notes.empty")
              : t("transcripts.empty")}
        </p>
      ) : (
        <ul className="meeting-list">
          {shown.map((m) => (
            <li key={m.id}>
              <button className="meeting-item" onClick={() => onOpen(m.id)}>
                <span className="meeting-title">{m.title}</span>
                <span className="meeting-meta">
                  {formatDateTime(m.startedAt)} · {m.endedAt ? formatDuration(m.durationMs) : t("common.inProgress")} ·{" "}
                  {t("common.sentences", { count: m.segmentCount })}
                </span>
                {notes && m.preview && <span className="meeting-preview">{m.preview}</span>}
                {!notes && m.hasNotes && <span className="badge">{t("transcripts.notesBadge")}</span>}
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
