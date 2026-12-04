import { useEffect, useState } from "react";
import { api, EVENTS } from "../api";
import { formatDateTime, formatDuration } from "../format";
import { useTauriEvent } from "../hooks";
import type { MeetingSummary } from "../types";

type Props = {
  onOpen: (id: string) => void;
};

export function MeetingsView({ onOpen }: Props) {
  const [meetings, setMeetings] = useState<MeetingSummary[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  function load() {
    api
      .listMeetings()
      .then(setMeetings)
      .catch((e) => setError(String(e)));
  }

  useEffect(load, []);
  useTauriEvent(EVENTS.meetingsChanged, load);

  if (error) return <p className="error">{error}</p>;
  if (!meetings) return <p className="placeholder">Cargando…</p>;
  if (meetings.length === 0) {
    return (
      <section className="panel">
        <p className="placeholder">Todavía no hay reuniones. Graba la primera desde la pestaña Grabación.</p>
      </section>
    );
  }

  return (
    <section className="panel">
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
    </section>
  );
}
