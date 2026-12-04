import { useEffect, useState } from "react";
import { api } from "../api";
import { speakerName } from "../format";
import type { MeetingMeta, Segment } from "../types";

type Props = {
  meetingId: string;
  segments: Segment[];
  meta: MeetingMeta;
  onMetaChange: (meta: MeetingMeta) => void;
  /** Se han separado las voces: hay que recargar la reunión. */
  onDiarized: () => void;
};

/** Personas detectadas dentro de «Otros» y su nombre (D31). */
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

  return (
    <div className="voices">
      <span className="field-label">Voces</span>
      {speakers.map((n) => (
        <VoiceRow
          key={n}
          speaker={n}
          name={meta.speakerNames[String(n)] ?? ""}
          participants={meta.participants}
          onSave={async (name) => onMetaChange(await api.setSpeakerName(meetingId, n, name))}
        />
      ))}
      <datalist id="participantes-voces">
        {meta.participants.map((p) => (
          <option key={p} value={p} />
        ))}
      </datalist>
      <span className="help">
        Separadas automáticamente: pon nombre a cada voz para que la transcripción y las notas lo usen
        (regenera las notas después).{" "}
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
  participants,
  onSave,
}: {
  speaker: number;
  name: string;
  participants: string[];
  onSave: (name: string) => Promise<void>;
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
    </div>
  );
}
