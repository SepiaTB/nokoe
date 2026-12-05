import { useTranslation } from "react-i18next";
import { formatDuration, speakerName } from "../format";
import type { Segment } from "../types";

export type ViewSegment = Segment & { draft?: boolean };

type Props = {
  segments: ViewSegment[];
  emptyText: string;
  /** Names of the people detected when separating voices. */
  speakerNames?: Record<string, string>;
};

/** Transcript segments, without echo. The container handles scrolling. */
export function TranscriptList({ segments, emptyText, speakerNames = {} }: Props) {
  // Re-renders when the language changes ("Me", "Others", "Person N").
  useTranslation();
  const visible = segments.filter((s) => !s.echo);

  if (visible.length === 0) {
    return <p className="placeholder">{emptyText}</p>;
  }

  return (
    <ol className="transcript-list">
      {visible.map((s) => (
        <li key={s.id} className={`line ${s.channel}${s.draft ? " draft" : ""}`}>
          <span className="time">{formatDuration(s.startMs)}</span>
          <span
            className={`speaker ${s.channel}${s.speaker != null ? ` voice-${s.speaker % 4}` : ""}`}
          >
            {speakerName(s, speakerNames)}
          </span>
          <span className="text">{s.text}</span>
        </li>
      ))}
    </ol>
  );
}
