import { useEffect, useRef } from "react";
import { formatDuration, SPEAKER_LABEL } from "../format";
import type { Segment } from "../types";

export type ViewSegment = Segment & { draft?: boolean };

type Props = {
  segments: ViewSegment[];
  /** Desplaza automáticamente al final cuando llegan frases nuevas. */
  follow?: boolean;
  emptyText: string;
};

export function TranscriptList({ segments, follow = false, emptyText }: Props) {
  const endRef = useRef<HTMLDivElement>(null);
  const visible = segments.filter((s) => !s.echo);

  useEffect(() => {
    if (follow) endRef.current?.scrollIntoView({ block: "end" });
  }, [follow, visible.length, visible[visible.length - 1]?.text]);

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
      <div ref={endRef} />
    </ol>
  );
}
