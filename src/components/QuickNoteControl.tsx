import { NotebookPen } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../api";
import { useRecordingStatus } from "../hooks";

type Props = {
  /** Shortcut to show in the tooltip. */
  shortcut?: string;
  /** For example, while the transcription model is still loading. */
  disabled?: boolean;
  /** The core's error, if the button could not do its job (null: clear it). */
  onError: (message: string | null) => void;
  /** Called after the button started, marked or finished a note: the Transcripts list's start card then shows the Notes list (D92). */
  onToggled?: () => void;
};

/**
 * The "Quick note" button (D59). One button for every state, like the shortcut:
 * - nothing recording: starts a note of its own;
 * - a meeting is being recorded: marks where the note starts, then saves the fragment;
 * - a note of its own is being recorded: finishes it.
 */
export function QuickNoteControl({ shortcut, disabled, onError, onToggled }: Props) {
  const { t } = useTranslation();
  const status = useRecordingStatus();
  const [busy, setBusy] = useState(false);

  const open = status.session?.kind === "note" || !!status.quickNote;

  async function toggle() {
    setBusy(true);
    onError(null);
    try {
      await api.toggleQuickNote();
      onToggled?.();
    } catch (e) {
      onError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function cancel() {
    try {
      await api.cancelQuickNote();
    } catch (e) {
      onError(String(e));
    }
  }

  const title = shortcut ? t("recording.quickNoteTitle", { shortcut }) : undefined;
  return (
    <span className="quick-note-control">
      <button
        className={open ? "with-icon primary" : "with-icon"}
        onClick={toggle}
        disabled={busy || disabled || status.state === "stopping"}
        title={open ? t("recording.quickNoteHint") : title}
      >
        <NotebookPen size={16} aria-hidden />
        {open ? t("recording.finishQuickNote") : t("recording.quickNote")}
      </button>
      {status.quickNote && (
        <button onClick={cancel} disabled={busy}>
          {t("recording.cancelQuickNote")}
        </button>
      )}
    </span>
  );
}
