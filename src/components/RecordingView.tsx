import { useEffect, useRef, useState } from "react";
import { api, EVENTS } from "../api";
import { formatDuration } from "../format";
import { useNow, useTauriEvent } from "../hooks";
import type {
  AppInfo,
  AudioLevelEvent,
  EngineStatus,
  LiveNotesEvent,
  MeetingMeta,
  ModelStatus,
  RecordingStatus,
  SegmentRemovedEvent,
  TranscriptSegmentEvent,
} from "../types";
import { ChipsInput } from "./ChipsInput";
import { FollowScroll } from "./FollowScroll";
import { LevelMeter } from "./LevelMeter";
import { Markdown } from "./Markdown";
import { ModelSetup } from "./ModelSetup";
import { TranscriptList, type ViewSegment } from "./TranscriptList";

type Props = {
  info: AppInfo | null;
  onOpenMeeting: (id: string) => void;
};

function upsert(list: ViewSegment[], segment: ViewSegment): ViewSegment[] {
  const index = list.findIndex((s) => s.id === segment.id);
  const next = index >= 0 ? list.map((s, i) => (i === index ? segment : s)) : [...list, segment];
  return next.sort((a, b) => a.startMs - b.startMs);
}

export function RecordingView({ info, onOpenMeeting }: Props) {
  const [model, setModel] = useState<ModelStatus | null>(null);
  const [engine, setEngine] = useState<EngineStatus | null>(null);
  const [recording, setRecording] = useState<RecordingStatus>({ state: "idle", session: null });
  const [levels, setLevels] = useState<AudioLevelEvent>({ mic: 0, system: 0 });
  const [segments, setSegments] = useState<ViewSegment[]>([]);
  const [liveNotes, setLiveNotes] = useState<string | null>(null);
  const [lastMeeting, setLastMeeting] = useState<MeetingMeta | null>(null);
  const [participants, setParticipants] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const session = recording.session;
  const isRecording = recording.state === "recording";
  const now = useNow(isRecording);
  const elapsed = session ? now - Date.parse(session.startedAt) : 0;

  async function refresh() {
    const [m, e, r] = await Promise.all([
      api.getModelStatus(),
      api.getEngineStatus(),
      api.getRecordingStatus(),
    ]);
    setModel(m);
    setEngine(e);
    setRecording(r);
    // Si la ventana se abre con una grabación en marcha, se siguen sus frases desde ahora.
    if (r.session && shownMeeting.current === null) shownMeeting.current = r.session.meetingId;
  }

  useEffect(() => {
    refresh().catch((e) => setError(String(e)));
  }, []);

  // Reunión cuya transcripción se está mostrando.
  const shownMeeting = useRef<string | null>(null);

  function resetView(meetingId: string | null) {
    shownMeeting.current = meetingId;
    setSegments([]);
    setLiveNotes(null);
    setLastMeeting(null);
    setParticipants([]);
  }

  async function saveParticipants(list: string[]) {
    setParticipants(list);
    if (!session) return;
    try {
      await api.setParticipants(session.meetingId, list);
    } catch (e) {
      setError(String(e));
    }
  }

  useTauriEvent<EngineStatus>(EVENTS.engineStatus, setEngine);
  useTauriEvent<RecordingStatus>(EVENTS.recordingState, (status) => {
    // Grabación nueva (por ejemplo desde el atajo o el icono): se limpia la vista.
    const id = status.session?.meetingId ?? null;
    if (status.state === "recording" && id !== shownMeeting.current) resetView(id);
    // Al terminar, un borrador sin frase final no se llegó a confirmar: se quita.
    if (status.state === "idle") setSegments((list) => list.filter((s) => !s.draft));
    setRecording(status);
  });
  useTauriEvent<AudioLevelEvent>(EVENTS.audioLevel, setLevels);
  useTauriEvent<TranscriptSegmentEvent>(EVENTS.transcriptSegment, (e) => {
    if (e.meetingId !== shownMeeting.current) return;
    setSegments((list) => upsert(list, { ...e.segment, draft: !e.isFinal }));
  });
  useTauriEvent<SegmentRemovedEvent>(EVENTS.transcriptSegmentRemoved, (e) => {
    if (e.meetingId !== shownMeeting.current) return;
    setSegments((list) => list.filter((s) => s.id !== e.id));
  });
  useTauriEvent<LiveNotesEvent>(EVENTS.liveNotes, (e) => {
    if (e.meetingId !== shownMeeting.current) return;
    setLiveNotes(e.markdown);
  });

  async function start() {
    setBusy(true);
    setError(null);
    try {
      const info = await api.startRecording();
      if (info.meetingId !== shownMeeting.current) resetView(info.meetingId);
      setRecording({ state: "recording", session: info });
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  async function stop() {
    setBusy(true);
    setError(null);
    try {
      const meta = await api.stopRecording();
      setLastMeeting(meta);
      setLevels({ mic: 0, system: 0 });
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  if (!model || !engine) {
    return <section className="panel"><p className="placeholder">Cargando…</p></section>;
  }

  if (!model.ready) {
    return (
      <section className="panel">
        <ModelSetup status={model} onDownloaded={() => refresh()} />
      </section>
    );
  }

  const hasMic = session?.sources.some((s) => s.channel === "mic") ?? true;
  const hasSystem = session?.sources.some((s) => s.channel === "system") ?? true;
  const engineReady = engine.state === "ready";

  let statusText = "Listo para grabar";
  if (engine.state === "loading") statusText = "Cargando el modelo…";
  if (engine.state === "error") statusText = "El modelo no se pudo cargar";
  if (recording.state === "recording") statusText = `Grabando · ${formatDuration(elapsed)}`;
  if (recording.state === "stopping") statusText = "Guardando la grabación…";

  return (
    <section className="panel">
      <div className="controls">
        <div className={`status ${recording.state}`}>
          <span className="dot" aria-hidden="true" />
          <span>{statusText}</span>
        </div>
        {isRecording ? (
          <button className="primary danger" onClick={stop} disabled={busy}>
            Parar
          </button>
        ) : (
          <button
            className="primary"
            onClick={start}
            disabled={busy || !engineReady || recording.state === "stopping"}
            title={info ? `Atajo: ${info.recordShortcut}` : undefined}
          >
            Empezar a grabar
          </button>
        )}
      </div>

      {engine.state === "error" && <p className="error">{engine.error}</p>}
      {error && <p className="error">{error}</p>}
      {session?.warnings.map((w) => (
        <p key={w} className="warning">{w}</p>
      ))}

      <div className="meters">
        <LevelMeter
          label="Yo"
          level={levels.mic}
          active={isRecording && hasMic}
          hint={session?.sources.find((s) => s.channel === "mic")?.deviceName}
        />
        <LevelMeter
          label="Otros"
          level={levels.system}
          active={isRecording && hasSystem}
          hint={session?.sources.find((s) => s.channel === "system")?.deviceName}
        />
      </div>

      {isRecording && (
        <ChipsInput
          id="participantes-grabacion"
          label="Participantes (opcional)"
          values={participants}
          onChange={saveParticipants}
          placeholder="Quién está en la reunión"
        />
      )}

      {lastMeeting && (
        <div className="card saved">
          <span>Reunión guardada · {formatDuration(lastMeeting.durationMs)}</span>
          <button onClick={() => onOpenMeeting(lastMeeting.id)}>Ver reunión</button>
        </div>
      )}

      {liveNotes && (
        <details className="card live-notes" open>
          <summary>Notas en vivo</summary>
          <Markdown text={liveNotes} />
        </details>
      )}

      <FollowScroll
        className="transcript"
        label="Transcripción"
        follow={isRecording}
        changeKey={`${segments.length}:${segments.reduce((n, s) => n + s.text.length, 0)}`}
      >
        <TranscriptList
          segments={segments}
          emptyText={
            isRecording
              ? "Escuchando… Las frases aparecerán aquí mientras se habla."
              : `Pulsa «Empezar a grabar»${info ? ` o ${info.recordShortcut}` : ""}. Se transcribe tu micrófono («Yo») y el audio del ordenador («Otros»).`
          }
        />
      </FollowScroll>
    </section>
  );
}
