import { useEffect, useState } from "react";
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

/** People detected within "Otros" (others) and their names (D31). */
export function VoicesPanel({ meetingId, segments, meta, onMetaChange, onDiarized }: Props) {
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
        setMessage("Faltan los modelos de separación de voces: descárgalos en Ajustes → Transcripción.");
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
            {busy ? "Separando voces…" : "Separar las voces de «Otros»"}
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
        <span className="field-label">Voces</span>
        {pending.length > 1 && (
          <button className="link inline" onClick={() => update(api.acceptSpeakerSuggestions(meetingId))}>
            Aceptar los {pending.length} nombres sugeridos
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
        Separadas automáticamente: pon nombre a cada voz para que la transcripción y las notas lo usen
        (regenera las notas después). Al generar las notas, la IA sugiere los nombres que deduce.{" "}
        <button className="link inline" onClick={diarize} disabled={busy}>
          {busy ? "Separando…" : "Volver a separar"}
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
  const [draft, setDraft] = useState(name);
  useEffect(() => setDraft(name), [name]);
  const save = () => draft.trim() !== name && onSave(draft.trim());

  return (
    <div className="voice-row">
      <span className={`speaker system voice-${speaker % 4}`}>{speakerName({ channel: "system", speaker })}</span>
      <input
        aria-label={`Nombre de la persona ${speaker + 1}`}
        list="participantes-voces"
        value={draft}
        placeholder={participants.length ? "Elige o escribe un nombre" : "Escribe un nombre"}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => {
          if (e.key === "Enter") save();
        }}
      />
      {suggestion && !draft.trim() && (
        <span className="chip voice-suggestion" title="Nombre que deduce la IA por el contexto">
          <button
            className="accept"
            onClick={() => onSave(suggestion)}
            aria-label={`Usar «${suggestion}» para la persona ${speaker + 1}`}
          >
            ¿{suggestion}? ✓
          </button>
          <button onClick={onDismiss} aria-label={`Descartar «${suggestion}»`}>
            ×
          </button>
        </span>
      )}
    </div>
  );
}
