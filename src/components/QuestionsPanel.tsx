import { useEffect, useState } from "react";
import { api } from "../api";
import type { Question } from "../types";
import { Markdown } from "./Markdown";

const SUGGESTIONS = [
  "¿Qué tareas me tocan a mí?",
  "¿Qué se decidió y por qué?",
  "¿Qué quedó pendiente de confirmar?",
  "Resume lo que dijo cada persona.",
];

type Props = {
  meetingId: string;
  /** No AI is configured: asking is not possible. */
  disabled: boolean;
  onOpenSettings: () => void;
};

/** Conversation with the AI about a meeting, with the transcript and notes as context (D33). */
export function QuestionsPanel({ meetingId, disabled, onOpenSettings }: Props) {
  const [questions, setQuestions] = useState<Question[]>([]);
  const [draft, setDraft] = useState("");
  const [asking, setAsking] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.getQuestions(meetingId).then(setQuestions).catch(() => undefined);
  }, [meetingId]);

  async function ask(question: string) {
    const text = question.trim();
    if (!text || asking) return;
    setError(null);
    setAsking(text);
    setDraft("");
    try {
      setQuestions(await api.askMeeting(meetingId, text));
    } catch (e) {
      setError(String(e));
      setDraft(text);
    } finally {
      setAsking(null);
    }
  }

  async function clear() {
    await api.clearQuestions(meetingId);
    setQuestions([]);
  }

  if (disabled) {
    return (
      <p className="placeholder">
        Para preguntar sobre la reunión, activa las notas con IA en{" "}
        <button className="link inline" onClick={onOpenSettings}>
          Ajustes
        </button>
        : se usa la misma IA.
      </p>
    );
  }

  return (
    <div className="questions">
      {questions.length === 0 && !asking && (
        <p className="placeholder">
          Pregunta lo que quieras sobre esta reunión. La IA responde con la transcripción y las notas, sin
          inventar, e indica el minuto cuando ayuda.
        </p>
      )}
      {questions.map((q, i) => (
        <div key={i} className="qa">
          <p className="qa-question">{q.question}</p>
          <Markdown text={q.answer} />
        </div>
      ))}
      {asking && (
        <div className="qa">
          <p className="qa-question">{asking}</p>
          <p className="placeholder">Pensando…</p>
        </div>
      )}
      {error && <p className="error">{error}</p>}

      {questions.length === 0 && !asking && (
        <div className="suggestions" aria-label="Sugerencias">
          {SUGGESTIONS.map((s) => (
            <button key={s} type="button" className="suggestion" onClick={() => ask(s)}>
              {s}
            </button>
          ))}
        </div>
      )}

      <form
        className="row ask"
        onSubmit={(e) => {
          e.preventDefault();
          ask(draft);
        }}
      >
        <input
          aria-label="Pregunta sobre la reunión"
          value={draft}
          placeholder="Escribe una pregunta…"
          onChange={(e) => setDraft(e.target.value)}
          disabled={asking !== null}
        />
        <button className="primary" type="submit" disabled={!draft.trim() || asking !== null}>
          Preguntar
        </button>
      </form>
      {questions.length > 0 && (
        <button className="link" onClick={clear} disabled={asking !== null}>
          Borrar la conversación
        </button>
      )}
    </div>
  );
}
