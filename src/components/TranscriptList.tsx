import { formatDuration, SPEAKER_LABEL } from "../format";
import type { Segment } from "../types";

export type ViewSegment = Segment & { draft?: boolean };

type Props = {
  segments: ViewSegment[];
  emptyText: string;
};

/** Frases de la transcripción, sin el eco. El scroll lo lleva el contenedor. */
export function TranscriptList({ segments, emptyText }: Props) {
  const visible = segments.filter((s) => !s.echo);

  if (visible.length === 0) {
    return <p className="placeholder">{emptyText}</p>;
  }

  return (
    <ol className="transcript-list">
      {visible.map((s) => (
        <li key={s.id} className={`line ${s.channel}${s.draft ? " draft" : ""}`}>
          <span className="time">{formatDuration(s.startMs)}</span>
          <span className={`speaker ${s.channel}`}>{SPEAKER_LABEL[s.channel]}</span>
          <span className="text">{s.text}</span>
        </li>
      ))}
    </ol>
  );
}
