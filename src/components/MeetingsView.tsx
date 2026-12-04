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
  const [query, setQuery] = useState("");
  const [reloadKey, setReloadKey] = useState(0);
  const [error, setError] = useState<string | null>(null);

  // Busca con un pequeño retardo para no lanzar una búsqueda por cada tecla.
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
      {(!empty || query) && (
        <input
          type="search"
          placeholder="Buscar en títulos, notas y transcripciones…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
      )}

      {empty ? (
        <p className="placeholder">
          {query
            ? "Ninguna reunión coincide con la búsqueda."
            : "Todavía no hay reuniones. Graba la primera desde la pestaña Grabación."}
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
