import { open } from "@tauri-apps/plugin-dialog";
import { FileAudio, Link as LinkIcon, Mic, NotebookPen } from "lucide-react";
import { type FormEvent, type ReactNode, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { formatDateTime, formatDuration, formatPercent } from "../format";
import { useTauriEvent } from "../hooks";
import type { ImportProgressEvent, MeetingSummary } from "../types";
import { QuickNoteControl } from "./QuickNoteControl";

type Props = {
  onOpen: (id: string) => void;
  /** Which list: the recordings and imported audio, or the quick notes (D59). Transcripts by default. */
  section?: "transcripts" | "notes";
  /** Shortcut of the quick note, for the button's tooltip and the quick note start card. */
  quickNoteShortcut?: string;
  /** The "Record a meeting" start card (D92): shows the Recording view. */
  onRecord?: () => void;
  /** After the Transcripts list's quick note card started or finished a note (D92): shows the Notes list, where the note is. */
  onShowNotes?: () => void;
  /** The system (`AppInfo.platform`): on Linux there is no start card for importing from a URL (D92). */
  platform?: string;
};

/**
 * The "Transcripts" list (recordings and imported audio) or the "Notes" list (quick
 * notes). Both are meetings in the code and on disk (D49); they are told apart by their
 * kind (D59). With nothing saved yet, each list shows start cards (D92).
 */
export function MeetingsView({
  onOpen,
  section = "transcripts",
  quickNoteShortcut,
  onRecord,
  onShowNotes,
  platform,
}: Props) {
  const { t } = useTranslation();
  /** The list on screen, with the search it answers: `query` is already the next one while that list loads. */
  const [loaded, setLoaded] = useState<{ query: string; meetings: MeetingSummary[] } | null>(null);
  const [query, setQuery] = useState("");
  const [reloadKey, setReloadKey] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [importing, setImporting] = useState<ImportProgressEvent | null>(null);
  const [importError, setImportError] = useState<string | null>(null);
  const notes = section === "notes";
  const [urlOpen, setUrlOpen] = useState(false);
  const [url, setUrl] = useState("");
  const urlInput = useRef<HTMLInputElement>(null);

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

  /** "Import from URL" (D52): the core downloads the audio with yt-dlp and goes on as "Import audio". */
  async function importUrl(e: FormEvent) {
    e.preventDefault();
    const address = url.trim();
    if (!address) return;
    setImportError(null);
    setUrlOpen(false);
    setUrl("");
    try {
      setImporting({ file: address, stage: "preparing", progress: 0, meetingId: null, error: null });
      const id = await api.importUrl(address);
      setImporting(null);
      onOpen(id);
    } catch (e) {
      setImporting(null);
      setImportError(String(e));
    }
  }

  /** The "Transcribe a video or podcast" start card (D92): opens the address field, or puts the cursor back in it if it is open. */
  function pasteLink() {
    setUrlOpen(true);
    urlInput.current?.focus();
  }

  // Search after a short delay so we don't fire a search on every keystroke.
  useEffect(() => {
    let cancelled = false;
    const id = window.setTimeout(() => {
      api
        .listMeetings(query)
        .then((meetings) => !cancelled && setLoaded({ query, meetings }))
        .catch((e) => !cancelled && setError(String(e)));
    }, query ? 250 : 0);
    return () => {
      cancelled = true;
      window.clearTimeout(id);
    };
  }, [query, reloadKey]);

  useTauriEvent(EVENTS.meetingsChanged, () => setReloadKey((k) => k + 1));

  if (error) return <p className="error">{error}</p>;
  if (!loaded) return <p className="placeholder">{t("common.loading")}</p>;

  const shown = loaded.meetings.filter((m) => (m.kind === "note") === notes);
  const empty = shown.length === 0;
  // Nothing saved yet: start cards instead of a one-line message (D92). Only when the list on screen answers an
  // empty search: a search just cleared still shows its own result, and the search field has to stay.
  const starting = empty && !loaded.query;
  // On Linux the core cannot import from a URL (D58, `asset_name` in ytdlp.rs): the card would promise what fails.
  const canImportUrl = platform !== "linux";

  return (
    <section className="panel">
      <div className="meetings-toolbar">
        {!starting && (
          <input
            type="search"
            placeholder={notes ? t("notes.search") : t("transcripts.search")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        )}
        {notes ? (
          // While the start card shows, the Quick note button is in it (D92).
          !starting && <QuickNoteControl shortcut={quickNoteShortcut} onError={setImportError} />
        ) : (
          <div className="import-buttons">
            <button
              className="with-icon"
              onClick={importAudio}
              disabled={importing !== null}
              title={t("transcripts.importTitle")}
            >
              <FileAudio size={16} aria-hidden />
              {t("transcripts.import")}
            </button>
            <button
              className="with-icon"
              onClick={() => setUrlOpen((open) => !open)}
              disabled={importing !== null}
              aria-expanded={urlOpen}
              title={t("transcripts.importUrlTitle")}
            >
              <LinkIcon size={16} aria-hidden />
              {t("transcripts.importUrl")}
            </button>
          </div>
        )}
      </div>
      {!notes && urlOpen && importing === null && (
        <form className="url-import" onSubmit={importUrl}>
          <div className="url-row">
            <input
              ref={urlInput}
              type="text"
              inputMode="url"
              autoFocus
              aria-label={t("transcripts.urlLabel")}
              placeholder={t("transcripts.urlPlaceholder")}
              value={url}
              onChange={(e) => setUrl(e.target.value)}
            />
            <button type="submit" className="primary" disabled={!url.trim()}>
              {t("transcripts.urlSubmit")}
            </button>
            <button type="button" onClick={() => setUrlOpen(false)}>
              {t("transcripts.urlCancel")}
            </button>
          </div>
          <p className="hint">{t("transcripts.urlNotice")}</p>
        </form>
      )}
      {importing && (
        <div className="import-progress" role="status">
          <span>
            {t("transcripts.importing", { file: importing.file })}{" "}
            {importing.stage === "decoding"
              ? t("transcripts.decoding")
              : importing.stage === "preparing"
                ? t("transcripts.preparing", { percent: formatPercent(importing.progress) })
                : importing.stage === "downloading"
                  ? t("transcripts.downloading", { percent: formatPercent(importing.progress) })
                  : t("transcripts.transcribing", { percent: formatPercent(importing.progress) })}
          </span>
          <progress value={importing.stage === "decoding" ? undefined : importing.progress} max={1} />
        </div>
      )}
      {importError && <p className="error">{importError}</p>}

      {starting ? (
        <>
          <p className="placeholder">{notes ? t("notes.empty") : t("transcripts.empty")}</p>
          <ul className="start-cards">
            {!notes && (
              <>
                <StartCard icon={<Mic size={18} aria-hidden />} title={t("start.record.title")} body={t("start.record.body")}>
                  <button onClick={onRecord}>{t("start.record.action")}</button>
                </StartCard>
                <StartCard
                  icon={<FileAudio size={18} aria-hidden />}
                  title={t("start.importFile.title")}
                  body={t("start.importFile.body")}
                >
                  <button onClick={importAudio} disabled={importing !== null}>
                    {t("start.importFile.action")}
                  </button>
                </StartCard>
                {canImportUrl && (
                  <StartCard
                    icon={<LinkIcon size={18} aria-hidden />}
                    title={t("start.importUrl.title")}
                    body={t("start.importUrl.body")}
                  >
                    <button onClick={pasteLink} disabled={importing !== null}>
                      {t("start.importUrl.action")}
                    </button>
                  </StartCard>
                )}
              </>
            )}
            <StartCard
              icon={<NotebookPen size={18} aria-hidden />}
              title={t("start.quickNote.title")}
              body={t("start.quickNote.body")}
              hint={quickNoteShortcut ? t("start.quickNote.shortcut", { shortcut: quickNoteShortcut }) : undefined}
            >
              <QuickNoteControl
                shortcut={quickNoteShortcut}
                onError={setImportError}
                onToggled={notes ? undefined : onShowNotes}
              />
            </StartCard>
          </ul>
        </>
      ) : empty ? (
        <p className="placeholder">{notes ? t("notes.noMatch") : t("transcripts.noMatch")}</p>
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

/** One start card of an empty list (D92): what Nokoe can do, in a sentence, and the button that does it. */
function StartCard({
  icon,
  title,
  body,
  hint,
  children,
}: {
  icon: ReactNode;
  title: string;
  body: string;
  /** A second, smaller line, such as a shortcut. */
  hint?: string;
  /** The button. */
  children: ReactNode;
}) {
  return (
    <li className="card start-card">
      <h3 className="start-card-title">
        {icon}
        {title}
      </h3>
      <p>{body}</p>
      {hint && <p className="help">{hint}</p>}
      <div className="start-card-action">{children}</div>
    </li>
  );
}
