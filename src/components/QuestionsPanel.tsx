import { useEffect, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { api } from "../api";
import type { Question } from "../types";
import { Markdown } from "./Markdown";

const SUGGESTIONS = [
  "questions.suggestionMine",
  "questions.suggestionDecided",
  "questions.suggestionPending",
  "questions.suggestionEach",
] as const;

type Props = {
  meetingId: string;
  /** No AI is configured: asking is not possible. */
  disabled: boolean;
  onOpenSettings: () => void;
};

/** Conversation with the AI about a meeting, with the transcript and notes as context (D33). */
export function QuestionsPanel({ meetingId, disabled, onOpenSettings }: Props) {
  const { t } = useTranslation();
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
        <Trans
          i18nKey="questions.disabled"
          components={{ settings: <button className="link inline" onClick={onOpenSettings} /> }}
        />
      </p>
    );
  }

  return (
    <div className="questions">
      {questions.length === 0 && !asking && (
        <p className="placeholder">{t("questions.intro")}</p>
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
          <p className="placeholder">{t("questions.thinking")}</p>
        </div>
      )}
      {error && <p className="error">{error}</p>}

      {questions.length === 0 && !asking && (
        <div className="suggestions" aria-label={t("common.suggestions")}>
          {SUGGESTIONS.map((key) => (
            <button key={key} type="button" className="suggestion" onClick={() => ask(t(key))}>
              {t(key)}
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
          aria-label={t("questions.label")}
          value={draft}
          placeholder={t("questions.placeholder")}
          onChange={(e) => setDraft(e.target.value)}
          disabled={asking !== null}
        />
        <button className="primary" type="submit" disabled={!draft.trim() || asking !== null}>
          {t("questions.ask")}
        </button>
      </form>
      {questions.length > 0 && (
        <button className="link" onClick={clear} disabled={asking !== null}>
          {t("questions.clear")}
        </button>
      )}
    </div>
  );
}
