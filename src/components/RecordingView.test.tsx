import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import { segment, session } from "../test/fixtures";
import type { Segment } from "../types";
import { RecordingView } from "./RecordingView";

function setup({ modelReady = true } = {}) {
  core
    .on("get_model_status", { ready: modelReady, totalBytes: 670e6, missingBytes: modelReady ? 0 : 670e6, dir: "/m" })
    .on("get_engine_status", { state: "ready", engineName: "Parakeet", error: null })
    .on("get_recording_status", { state: "idle", session: null })
    .on("start_recording", session)
    .on("stop_recording", { id: session.meetingId, title: session.title, startedAt: session.startedAt, endedAt: null, durationMs: 61_000 });
  const onOpenMeeting = vi.fn();
  const onOpenNote = vi.fn();
  render(<RecordingView info={null} onOpenMeeting={onOpenMeeting} onOpenNote={onOpenNote} />);
  return { onOpenMeeting, onOpenNote, user: userEvent.setup() };
}

function sendSegment(s: Segment, isFinal: boolean, meetingId = session.meetingId) {
  core.emit(EVENTS.transcriptSegment, { meetingId, segment: s, isFinal });
}

async function startRecording(user: ReturnType<typeof userEvent.setup>) {
  await user.click(await screen.findByRole("button", { name: "Start recording" }));
  await screen.findByRole("button", { name: "Stop" });
}

const lines = () => within(screen.getByLabelText("Transcript")).queryAllByRole("listitem");

describe("Recording", () => {
  it("asks to download the model if it is not there yet", async () => {
    setup({ modelReady: false });
    expect(await screen.findByRole("button", { name: "Download model" })).toBeInTheDocument();
  });

  it("leaves the download card once the model becomes ready and engine-status arrives", async () => {
    setup({ modelReady: false });
    expect(await screen.findByRole("button", { name: "Download model" })).toBeInTheDocument();

    core.on("get_model_status", { ready: true, totalBytes: 670e6, missingBytes: 0, dir: "/m" });
    core.emit(EVENTS.engineStatus, { state: "ready", engineName: "Whisper Large v3 Turbo", error: null });

    expect(await screen.findByRole("button", { name: "Start recording" })).toBeInTheDocument();
  });

  it("replaces the draft with the final segment", async () => {
    const { user } = setup();
    await startRecording(user);

    sendSegment(segment("mic-0", "entonces el pres"), false);
    expect(lines()).toHaveLength(1);
    expect(lines()[0]).toHaveClass("draft");

    sendSegment(segment("mic-0", "Entonces el presupuesto se cierra el jueves."), true);
    expect(lines()).toHaveLength(1);
    expect(lines()[0]).not.toHaveClass("draft");
    expect(lines()[0]).toHaveTextContent("Entonces el presupuesto se cierra el jueves.");
  });

  it("does not show echo or segments from another meeting", async () => {
    const { user } = setup();
    await startRecording(user);

    sendSegment(segment("system-0", "Buenos días a todos."), true);
    sendSegment(segment("mic-0", "buenos días a todos", { echo: true }), true);
    sendSegment(segment("mic-1", "Esto es de otra reunión."), true, "otra-reunion");

    expect(lines()).toHaveLength(1);
    expect(lines()[0]).toHaveTextContent("Others");
  });

  it("a segment that turns into echo disappears", async () => {
    const { user } = setup();
    await startRecording(user);

    sendSegment(segment("mic-0", "vale entonces lo cerramos"), true);
    expect(lines()).toHaveLength(1);
    sendSegment(segment("mic-0", "vale entonces lo cerramos", { echo: true }), true);

    expect(lines()).toHaveLength(0);
  });

  it("stopping removes unconfirmed drafts and lets you open the meeting", async () => {
    const { user, onOpenMeeting } = setup();
    await startRecording(user);
    sendSegment(segment("system-0", "Gracias a todos."), true);
    sendSegment(segment("mic-1", "hasta lue"), false);

    await user.click(screen.getByRole("button", { name: "Stop" }));
    core.emit(EVENTS.recordingState, { state: "idle", session: null });

    expect(lines()).toHaveLength(1);
    await user.click(await screen.findByRole("button", { name: "Open transcript" }));
    expect(onOpenMeeting).toHaveBeenCalledWith(session.meetingId);
  });

  /** Fakes the transcript container's size (jsdom does not compute layout). */
  function layout(el: HTMLElement, { scrollTop }: { scrollTop: number }) {
    Object.defineProperty(el, "scrollHeight", { configurable: true, value: 1_000 });
    Object.defineProperty(el, "clientHeight", { configurable: true, value: 300 });
    Object.defineProperty(el, "scrollTop", { configurable: true, writable: true, value: scrollTop });
    fireEvent.scroll(el);
  }

  it("at the bottom, follows the latest content", async () => {
    const { user } = setup();
    await startRecording(user);
    const box = screen.getByLabelText("Transcript");
    layout(box, { scrollTop: 700 });

    sendSegment(segment("system-0", "Una frase nueva."), true);

    expect(box.scrollTop).toBe(1_000);
    expect(screen.queryByRole("button", { name: /Jump to latest/ })).not.toBeInTheDocument();
  });

  it("if you scrolled up to read, stays put and offers \"Jump to latest\"", async () => {
    const { user } = setup();
    await startRecording(user);
    const box = screen.getByLabelText("Transcript");
    layout(box, { scrollTop: 100 });

    sendSegment(segment("system-0", "Una frase nueva."), true);

    expect(box.scrollTop).toBe(100);
    await user.click(screen.getByRole("button", { name: /Jump to latest/ }));
    expect(box.scrollTop).toBe(1_000);
    expect(screen.queryByRole("button", { name: /Jump to latest/ })).not.toBeInTheDocument();
  });

  it("lets you add the meeting participants while recording", async () => {
    const { user } = setup();
    core.on("set_participants", ({ participants }) => ({ participants }));
    expect(screen.queryByLabelText("Participants (optional)")).not.toBeInTheDocument();
    await startRecording(user);

    await user.type(screen.getByLabelText("Participants (optional)"), "Ana{Enter}");

    expect(core.callsTo("set_participants")).toEqual([{ id: session.meetingId, participants: ["Ana"] }]);
  });

  describe("Quick note (D59)", () => {
    const noteSession = { ...session, meetingId: "2026-12-04_090000", kind: "note" as const };

    it("with nothing recording, starts a note of its own that the same button finishes", async () => {
      const { user } = setup();
      core.on("toggle_quick_note", { action: "started", meetingId: noteSession.meetingId });
      await user.click(await screen.findByRole("button", { name: "Quick note" }));
      expect(core.callsTo("toggle_quick_note")).toHaveLength(1);

      core.emit(EVENTS.recordingState, { state: "recording", session: noteSession, quickNote: null });
      expect(await screen.findByText(/Quick note · [\d:]+/)).toBeInTheDocument();
      // It is a note, not a meeting: no "Start recording" or "Stop".
      expect(screen.queryByRole("button", { name: "Start recording" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Stop" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Cancel note" })).not.toBeInTheDocument();

      core.on("toggle_quick_note", { action: "saved", meetingId: noteSession.meetingId });
      await user.click(screen.getByRole("button", { name: "Finish note" }));
      expect(core.callsTo("toggle_quick_note")).toHaveLength(2);
    });

    it("during a recording, marks the start and takes the fragment when pressed again", async () => {
      const { user } = setup();
      core.on("toggle_quick_note", { action: "marked", meetingId: null });
      await startRecording(user);

      await user.click(screen.getByRole("button", { name: "Quick note" }));
      expect(core.callsTo("toggle_quick_note")).toHaveLength(1);
      // The core reports the open note; the recording goes on.
      core.emit(EVENTS.recordingState, {
        state: "recording",
        session,
        quickNote: { startMs: 12_000, startedAt: new Date().toISOString() },
      });
      expect(await screen.findByText(/Recording · [\d:]+ · quick note 00:0\d/)).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "Stop" })).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Quick note" })).not.toBeInTheDocument();

      core.on("toggle_quick_note", { action: "saved", meetingId: "2026-12-03_100012" });
      await user.click(screen.getByRole("button", { name: "Finish note" }));
      expect(core.callsTo("toggle_quick_note")).toHaveLength(2);
    });

    it("a mark can be cancelled", async () => {
      const { user } = setup();
      core.on("cancel_quick_note", null);
      await startRecording(user);
      core.emit(EVENTS.recordingState, {
        state: "recording",
        session,
        quickNote: { startMs: 5_000, startedAt: new Date().toISOString() },
      });

      await user.click(await screen.findByRole("button", { name: "Cancel note" }));

      expect(core.callsTo("cancel_quick_note")).toHaveLength(1);
    });

    it("when a note is saved, offers to open it in Notes", async () => {
      const { onOpenNote } = setup();
      await screen.findByRole("button", { name: "Quick note" });

      core.emit(EVENTS.quickNoteSaved, { meetingId: "2026-12-04_090000-2", title: "Quick note 2026-12-04 09:00" });

      expect(screen.getByText("Quick note saved")).toBeInTheDocument();
      await userEvent.click(screen.getByRole("button", { name: "Open note" }));
      expect(onOpenNote).toHaveBeenCalledWith("2026-12-04_090000-2");
    });

    it("shows the core's error, for example if there is no speech in the fragment", async () => {
      const { user } = setup();
      core.on("toggle_quick_note", () => Promise.reject("No speech was transcribed in that part of the recording"));

      await user.click(await screen.findByRole("button", { name: "Quick note" }));

      expect(await screen.findByText(/No speech was transcribed/)).toBeInTheDocument();
    });
  });

  it("a recording started with the shortcut clears the previous view", async () => {
    const { user } = setup();
    await startRecording(user);
    sendSegment(segment("system-0", "Frase de la reunión anterior."), true);
    core.emit(EVENTS.recordingState, { state: "idle", session: null });

    core.emit(EVENTS.recordingState, { state: "recording", session: { ...session, meetingId: "nueva" } });

    expect(lines()).toHaveLength(0);
  });
});
