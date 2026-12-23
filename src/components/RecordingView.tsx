import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { formatDuration } from "../format";
import { useNow, usePageVisible, useTauriEvent } from "../hooks";
import type {
  AppInfo,
  EngineStatus,
  LiveNotesEvent,
  MeetingMeta,
  ModelStatus,
  QuickNoteSavedEvent,
  RecordingStatus,
  Segment,
  SegmentRemovedEvent,
  TranscriptSegmentEvent,
} from "../types";
import { ChipsInput } from "./ChipsInput";
import { FollowScroll } from "./FollowScroll";
import { LiveLevels } from "./LiveLevels";
import { Markdown } from "./Markdown";
import { ModelSetup } from "./ModelSetup";
import { QuickNoteControl } from "./QuickNoteControl";
import { TranscriptList, type ViewSegment } from "./TranscriptList";

type Props = {
  info: AppInfo | null;
  onOpenMeeting: (id: string) => void;
  /** Opens a quick note in the Notes section (D59). */
  onOpenNote: (id: string) => void;
};

function upsert(list: ViewSegment[], segment: ViewSegment): ViewSegment[] {
  const index = list.findIndex((s) => s.id === segment.id);
  const next = index >= 0 ? list.map((s, i) => (i === index ? segment : s)) : [...list, segment];
  return next.sort((a, b) => a.startMs - b.startMs);
}

/**
 * The view's transcript after catching up with the core's copy (`get_live_transcript`).
 * The copy is right for every sentence it has, except for an echo marked after it was
 * taken: the core never takes that mark back, so the view's stays. From the view, only
 * what is newer than the copy's latest sentence on the same channel is kept: drafts, and
 * sentences that arrived after the copy was taken. An older draft the copy lacks was
 * removed by the core (its sentence came out empty or was discarded), so it goes.
 */
function withLive(live: Segment[], view: ViewSegment[]): ViewSegment[] {
  const latest = { mic: -1, system: -1 };
  for (const s of live) latest[s.channel] = Math.max(latest[s.channel], s.startMs);
  const ids = new Set(live.map((s) => s.id));
  const newer = view.filter((s) => !ids.has(s.id) && s.startMs > latest[s.channel]);
  const echoes = new Set(view.filter((s) => s.echo).map((s) => s.id));
  const copy = live.map((s) => (echoes.has(s.id) ? { ...s, echo: true } : s));
  return [...copy, ...newer].sort((a, b) => a.startMs - b.startMs);
}

export function RecordingView({ info, onOpenMeeting, onOpenNote }: Props) {
  const { t } = useTranslation();
  const [model, setModel] = useState<ModelStatus | null>(null);
  const [engine, setEngine] = useState<EngineStatus | null>(null);
  const [recording, setRecording] = useState<RecordingStatus>({ state: "idle", session: null });
  const [segments, setSegments] = useState<ViewSegment[]>([]);
  const [liveNotes, setLiveNotes] = useState<string | null>(null);
  const [lastMeeting, setLastMeeting] = useState<MeetingMeta | null>(null);
  const [savedNote, setSavedNote] = useState<QuickNoteSavedEvent | null>(null);
  const [participants, setParticipants] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const session = recording.session;
  const isRecording = recording.state === "recording";
  // A hidden window keeps no clock re-rendering the view every second.
  const visible = usePageVisible();
  const now = useNow(isRecording && visible);
  const elapsed = session ? now - Date.parse(session.startedAt) : 0;
  const ownNote = session?.kind === "note";
  const quickNote = recording.quickNote ?? null;

  async function refresh() {
    const [m, e, r] = await Promise.all([
      api.getModelStatus(),
      api.getEngineStatus(),
      api.getRecordingStatus(),
    ]);
    setModel(m);
    setEngine(e);
    setRecording(r);
    // If the window opens while a recording is running, follow it, with what was already said.
    if (r.session && shownMeeting.current === null) {
      shownMeeting.current = r.session.meetingId;
      catchUp().catch(() => undefined);
    }
  }

  useEffect(() => {
    refresh().catch((e) => setError(String(e)));
  }, []);

  // Meeting whose transcript is being shown.
  const shownMeeting = useRef<string | null>(null);

  function resetView(meetingId: string | null) {
    shownMeeting.current = meetingId;
    setSegments([]);
    setLiveNotes(null);
    setLastMeeting(null);
    setSavedNote(null);
    setParticipants([]);
  }

  /** Takes the sentences the core has for the recording shown, keeping what is newer in the view. */
  async function catchUp() {
    const live = await api.getLiveTranscript();
    if (!live || live.meetingId !== shownMeeting.current) return;
    setSegments((list) => withLive(live.segments, list));
  }

  // Shown again after being hidden: catch up, in case the page missed sentences.
  useEffect(() => {
    if (visible && shownMeeting.current !== null) catchUp().catch(() => undefined);
  }, [visible]);

  async function saveParticipants(list: string[]) {
    setParticipants(list);
    if (!session) return;
    try {
      await api.setParticipants(session.meetingId, list);
    } catch (e) {
      setError(String(e));
    }
  }

  useTauriEvent<EngineStatus>(EVENTS.engineStatus, (e) => {
    setEngine(e);
    api.getModelStatus().then(setModel).catch(() => undefined);
  });
  useTauriEvent<RecordingStatus>(EVENTS.recordingState, (status) => {
    // New recording (for example from the shortcut or the tray icon): clear the view.
    const id = status.session?.meetingId ?? null;
    if (status.state === "recording" && id !== shownMeeting.current) resetView(id);
    // When it ends, a draft without a final segment was never confirmed: drop it.
    if (status.state === "idle") setSegments((list) => list.filter((s) => !s.draft));
    setRecording(status);
  });
  // A quick note was saved, from the button or from the shortcut (D59).
  useTauriEvent<QuickNoteSavedEvent>(EVENTS.quickNoteSaved, setSavedNote);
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
      // A quick note of its own is announced by the `quick-note-saved` event.
      if (meta.kind !== "note") setLastMeeting(meta);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  if (!model || !engine) {
    return <section className="panel"><p className="placeholder">{t("common.loading")}</p></section>;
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

  let statusText = t("recording.ready");
  if (engine.state === "loading") statusText = t("recording.loadingModel");
  if (engine.state === "error") statusText = t("recording.modelFailed");
  if (recording.state === "recording") {
    const time = formatDuration(elapsed);
    statusText = ownNote
      ? t("recording.quickNoteRecording", { elapsed: time })
      : quickNote
        ? t("recording.quickNoteMarking", {
            elapsed: time,
            duration: formatDuration(now - Date.parse(quickNote.startedAt)),
          })
        : t("recording.recording", { elapsed: time });
  }
  if (recording.state === "stopping") statusText = t("recording.saving");

  return (
    <section className="panel">
      <div className="controls">
        <div className={`status ${recording.state}`}>
          <span className="dot" aria-hidden="true" />
          <span>{statusText}</span>
        </div>
        <div className="control-buttons">
          {ownNote ? (
            // A quick note of its own: the same button as the note's, in its place.
            <QuickNoteControl shortcut={info?.quickNoteShortcut} onError={setError} />
          ) : (
            <>
              <QuickNoteControl
                shortcut={info?.quickNoteShortcut}
                disabled={!engineReady && !isRecording}
                onError={setError}
              />
              {isRecording ? (
                <button className="primary danger" onClick={stop} disabled={busy}>
                  {t("recording.stop")}
                </button>
              ) : (
                <button
                  className="primary"
                  onClick={start}
                  disabled={busy || !engineReady || recording.state === "stopping"}
                  title={info ? t("recording.shortcut", { shortcut: info.recordShortcut }) : undefined}
                >
                  {t("recording.start")}
                </button>
              )}
            </>
          )}
        </div>
      </div>

      {engine.state === "error" && <p className="error">{engine.error}</p>}
      {error && <p className="error">{error}</p>}
      {session?.warnings.map((w) => (
        <p key={w} className="warning">{w}</p>
      ))}

      <LiveLevels
        micActive={isRecording && hasMic}
        systemActive={isRecording && hasSystem}
        micHint={session?.sources.find((s) => s.channel === "mic")?.deviceName}
        systemHint={session?.sources.find((s) => s.channel === "system")?.deviceName}
      />

      {isRecording && !ownNote && (
        <ChipsInput
          id="participantes-grabacion"
          label={t("recording.participants")}
          values={participants}
          onChange={saveParticipants}
          placeholder={t("recording.participantsPlaceholder")}
        />
      )}

      {savedNote && (
        <div className="card saved">
          <span>{t("recording.quickNoteSaved")}</span>
          <button onClick={() => onOpenNote(savedNote.meetingId)}>{t("recording.openNote")}</button>
        </div>
      )}

      {lastMeeting && (
        <div className="card saved">
          <span>{t("recording.saved", { duration: formatDuration(lastMeeting.durationMs) })}</span>
          <button onClick={() => onOpenMeeting(lastMeeting.id)}>{t("recording.openSaved")}</button>
        </div>
      )}

      {liveNotes && (
        <details className="card live-notes" open>
          <summary>{t("recording.liveNotes")}</summary>
          <Markdown text={liveNotes} />
        </details>
      )}

      <FollowScroll
        className="transcript"
        label={t("recording.transcript")}
        follow={isRecording}
        changeKey={`${segments.length}:${segments.reduce((n, s) => n + s.text.length, 0)}`}
      >
        <TranscriptList
          segments={segments}
          emptyText={
            isRecording
              ? t("recording.listening")
              : info
                ? t("recording.emptyHintShortcut", { shortcut: info.recordShortcut })
                : t("recording.emptyHint")
          }
        />
      </FollowScroll>
    </section>
  );
}
