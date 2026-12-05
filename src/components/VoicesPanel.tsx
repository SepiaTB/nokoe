import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../api";
import { speakerName } from "../format";
import type { MeetingMeta, Segment } from "../types";

type Props = {
  meetingId: string;
  segments: Segment[];
  meta: MeetingMeta;
  onMetaChange: (meta: MeetingMeta) => void;
  /** Voices were separated: the meeting has to be reloaded. */
  onDiarized: () => void;
};

/** People detected within "Others" and their names (D31). */
export function VoicesPanel({ meetingId, segments, meta, onMetaChange, onDiarized }: Props) {
  const { t } = useTranslation();
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const system = segments.filter((s) => s.channel === "system" && !s.echo);
  const speakers = [...new Set(system.map((s) => s.speaker).filter((s): s is number => s != null))].sort(
    (a, b) => a - b,
  );

  async function diarize() {
    setBusy(true);
    setMessage(null);
    try {
      const count = await api.diarizeMeeting(meetingId);
      if (count === null) {
        setMessage(t("voices.missingModels"));
      } else {
        onDiarized();
      }
    } catch (e) {
      setMessage(String(e));
    } finally {
      setBusy(false);
    }
  }

  if (system.length === 0) return null;

  if (speakers.length === 0) {
    return (
      <div className="voices">
        <div className="actions">
          <button onClick={diarize} disabled={busy}>
            {busy ? t("voices.separating") : t("voices.separate")}
          </button>
        </div>
        {message && <p className="help">{message}</p>}
      </div>
    );
  }

  const suggestions = meta.speakerSuggestions ?? {};
  const pending = speakers.filter((n) => suggestions[String(n)] && !meta.speakerNames[String(n)]);

  async function update(change: Promise<MeetingMeta>) {
    try {
      onMetaChange(await change);
    } catch (e) {
      setMessage(String(e));
    }
  }

  return (
    <div className="voices">
      <div className="voices-header">
        <span className="field-label">{t("voices.title")}</span>
        {pending.length > 1 && (
          <button className="link inline" onClick={() => update(api.acceptSpeakerSuggestions(meetingId))}>
            {t("voices.acceptAll", { count: pending.length })}
          </button>
        )}
      </div>
      {speakers.map((n) => (
        <VoiceRow
          key={n}
          speaker={n}
          name={meta.speakerNames[String(n)] ?? ""}
          suggestion={pending.includes(n) ? suggestions[String(n)] : undefined}
          participants={meta.participants}
          onSave={(name) => update(api.setSpeakerName(meetingId, n, name))}
          onDismiss={() => update(api.dismissSpeakerSuggestion(meetingId, n))}
        />
      ))}
      <datalist id="participantes-voces">
        {meta.participants.map((p) => (
          <option key={p} value={p} />
        ))}
      </datalist>
      <span className="help">
        {t("voices.help")}{" "}
        <button className="link inline" onClick={diarize} disabled={busy}>
          {busy ? t("voices.separatingShort") : t("voices.separateAgain")}
        </button>
      </span>
      {message && <p className="help">{message}</p>}
    </div>
  );
}

function VoiceRow({
  speaker,
  name,
  suggestion,
  participants,
  onSave,
  onDismiss,
}: {
  speaker: number;
  name: string;
  /** Name the AI suggests, if the voice doesn't have one yet (D35). */
  suggestion?: string;
  participants: string[];
  onSave: (name: string) => Promise<void>;
  onDismiss: () => Promise<void>;
}) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(name);
  useEffect(() => setDraft(name), [name]);
  const save = () => draft.trim() !== name && onSave(draft.trim());

  return (
    <div className="voice-row">
      <span className={`speaker system voice-${speaker % 4}`}>{speakerName({ channel: "system", speaker })}</span>
      <input
        aria-label={t("voices.nameLabel", { number: speaker + 1 })}
        list="participantes-voces"
        value={draft}
        placeholder={participants.length ? t("voices.choosePlaceholder") : t("voices.typePlaceholder")}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => {
          if (e.key === "Enter") save();
        }}
      />
      {suggestion && !draft.trim() && (
        <span className="chip voice-suggestion" title={t("voices.suggestionTitle")}>
          <button
            className="accept"
            onClick={() => onSave(suggestion)}
            aria-label={t("voices.useSuggestion", { name: suggestion, number: speaker + 1 })}
          >
            {t("voices.suggestion", { name: suggestion })}
          </button>
          <button onClick={onDismiss} aria-label={t("voices.dismiss", { name: suggestion })}>
            ×
          </button>
        </span>
      )}
    </div>
  );
}
