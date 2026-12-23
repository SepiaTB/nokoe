import { useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../api";
import type { MeetingMeta, SuggestedCorrection } from "../types";

type Props = {
  meetingId: string;
  suggestions: SuggestedCorrection[];
  /** The notes, the voices or a re-transcription are under way. */
  disabled: boolean;
  /** A correction was applied (the transcript changed) or something failed: the meeting is reloaded. */
  onReload: () => void;
  onMetaChange: (meta: MeetingMeta) => void;
};

/**
 * Corrections the AI suggests for the transcript (#4). Applying one fixes this
 * transcript and adds it to Settings → Transcription → Corrections; one at a time.
 */
export function CorrectionsPanel({ meetingId, suggestions, disabled, onReload, onMetaChange }: Props) {
  const { t } = useTranslation();
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  // The last one could not be applied and is no longer suggested: only why.
  if (suggestions.length === 0) return message && <p className="help">{message}</p>;

  async function run(action: () => Promise<void>) {
    setBusy(true);
    setMessage(null);
    try {
      await action();
    } catch (e) {
      setMessage(String(e));
      onReload();
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="corrections">
      <span className="field-label">{t("corrections.title")}</span>
      <div className="correction-list">
        {suggestions.map((c) => (
          <span key={c.wrong} className="chip voice-suggestion" title={t("corrections.applyTitle")}>
            <button
              className="accept"
              disabled={busy || disabled}
              onClick={() =>
                run(async () => {
                  onMetaChange(await api.applyCorrectionSuggestion(meetingId, c.wrong));
                  onReload();
                })
              }
              aria-label={t("corrections.apply", { wrong: c.wrong, right: c.right })}
            >
              {t("corrections.suggestion", { wrong: c.wrong, right: c.right })}
            </button>
            <button
              disabled={busy || disabled}
              onClick={() => run(async () => onMetaChange(await api.dismissCorrectionSuggestion(meetingId, c.wrong)))}
              aria-label={t("corrections.dismiss", { wrong: c.wrong, right: c.right })}
            >
              ×
            </button>
          </span>
        ))}
      </div>
      <span className="help">{t("corrections.help")}</span>
      {message && <p className="help">{message}</p>}
    </div>
  );
}
