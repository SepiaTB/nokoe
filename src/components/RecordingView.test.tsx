import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import { segment, session } from "../test/fixtures";
import { fakeVisibility, setPageVisibility } from "../test/visibility";
import type { RecordingStatus, Segment } from "../types";
import { RecordingView } from "./RecordingView";

// Counts the renders of the transcript list, to check what re-renders it.
const transcriptRenders = vi.hoisted(() => ({ count: 0 }));
vi.mock("./TranscriptList", async (importOriginal) => {
  const actual = await importOriginal<typeof import("./TranscriptList")>();
  return {
    ...actual,
    TranscriptList: (props: Parameters<typeof actual.TranscriptList>[0]) => {
      transcriptRenders.count += 1;
      return actual.TranscriptList(props);
    },
  };
});

function setup({ modelReady = true, recording = { state: "idle", session: null } as RecordingStatus } = {}) {
  core
    .on("get_model_status", { ready: modelReady, totalBytes: 670e6, missingBytes: modelReady ? 0 : 670e6, dir: "/m" })
    .on("get_engine_status", { state: "ready", engineName: "Parakeet", error: null })
    .on("get_recording_status", recording)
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

  /** The meters' fills, mic first. */
  const meters = () => document.querySelectorAll<HTMLElement>(".meter-fill");

  it("a level event moves the meters without re-rendering the transcript", async () => {
    const { user } = setup();
    await startRecording(user);

    // From here on, nothing awaits: no timer (the clock) can re-render the view.
    const before = transcriptRenders.count;
    sendSegment(segment("system-0", "Buenos días a todos."), true);
    expect(transcriptRenders.count).toBeGreaterThan(before);
    const renders = transcriptRenders.count;
    for (let i = 1; i <= 20; i++) core.emit(EVENTS.audioLevel, { mic: i / 40, system: 0.5 });

    expect(transcriptRenders.count).toBe(renders);
    expect(meters()[0].style.transform).toBe("scaleX(0.5)");
    expect(meters()[1].style.transform).toBe("scaleX(0.5)");
  });

  it("each meter is live only while its own source is being recorded", async () => {
    core.on("get_live_transcript", null);
    setup({ recording: { state: "recording", session: { ...session, sources: [session.sources[1]] } } });
    await screen.findByRole("button", { name: "Stop" });
    await waitFor(() => expect(core.listenerCount(EVENTS.audioLevel)).toBe(1));
    const [mic, system] = [...meters()].map((fill) => fill.closest<HTMLElement>(".meter")!);

    core.emit(EVENTS.audioLevel, { mic: 0.25, system: 0.75 });
    expect(mic).toHaveTextContent("Me");
    expect(mic).toHaveClass("inactive");
    expect(mic).not.toHaveAttribute("title");
    expect(meters()[0].style.transform).toBe("scaleX(0)");
    expect(system).toHaveTextContent("Others");
    expect(system).not.toHaveClass("inactive");
    expect(system).toHaveAttribute("title", "Altavoces del MacBook");
    expect(meters()[1].style.transform).toBe("scaleX(0.75)");

    // The recording ends: a level that was on its way moves nothing.
    core.emit(EVENTS.recordingState, { state: "idle", session: null });
    core.emit(EVENTS.audioLevel, { mic: 0.25, system: 0.75 });
    expect(mic).toHaveClass("inactive");
    expect(system).toHaveClass("inactive");
    expect(meters()[0].style.transform).toBe("scaleX(0)");
    expect(meters()[1].style.transform).toBe("scaleX(0)");
  });

  it("a window opened with nothing recording does not ask for the live transcript", async () => {
    setup();
    await screen.findByRole("button", { name: "Start recording" });
    await act(() => new Promise((resolve) => setTimeout(resolve, 0)));

    expect(core.callsTo("get_live_transcript")).toHaveLength(0);
  });

  it("a window opened during a recording shows what was already said", async () => {
    core.on("get_live_transcript", {
      meetingId: session.meetingId,
      segments: [segment("system-0", "Buenos días a todos."), segment("mic-1", "Empezamos por el presupuesto.")],
    });
    setup({ recording: { state: "recording", session } });

    await waitFor(() => expect(lines()).toHaveLength(2));
    expect(lines()[1]).toHaveTextContent("Empezamos por el presupuesto.");
    expect(core.callsTo("get_live_transcript")).toHaveLength(1);
  });

  describe("With the window hidden and shown again", () => {
    it("the meters stop listening while the window is hidden; the sentences keep coming", async () => {
      const { user } = setup();
      await startRecording(user);
      await waitFor(() => expect(core.listenerCount(EVENTS.audioLevel)).toBe(1));

      setPageVisibility("hidden");
      await waitFor(() => expect(core.listenerCount(EVENTS.audioLevel)).toBe(0));
      expect(core.listenerCount(EVENTS.transcriptSegment)).toBe(1);
      expect(core.listenerCount(EVENTS.transcriptSegmentRemoved)).toBe(1);
      expect(core.listenerCount(EVENTS.liveNotes)).toBe(1);
      sendSegment(segment("system-0", "Buenos días a todos."), true);
      expect(lines()).toHaveLength(1);

      core.on("get_live_transcript", null);
      setPageVisibility("visible");
      await waitFor(() => expect(core.listenerCount(EVENTS.audioLevel)).toBe(1));
      core.emit(EVENTS.audioLevel, { mic: 0.25, system: 0.75 });
      expect(meters()[0].style.transform).toBe("scaleX(0.25)");
      expect(meters()[1].style.transform).toBe("scaleX(0.75)");
    });

    it("the meters do not listen when the window starts hidden", async () => {
      fakeVisibility("hidden");
      setup();
      await screen.findByRole("button", { name: "Start recording" });
      expect(meters()).toHaveLength(2);
      await act(() => new Promise((resolve) => setTimeout(resolve, 0)));
      expect(core.listenerCount(EVENTS.audioLevel)).toBe(0);

      setPageVisibility("visible");
      await waitFor(() => expect(core.listenerCount(EVENTS.audioLevel)).toBe(1));
    });

    it("the clock does not tick while the window is hidden", async () => {
      // Only the interval and the clock are faked; `shouldAdvanceTime` lets the fake clock
      // follow real time, so `findByText` and the fake core work as usual.
      vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "Date"], shouldAdvanceTime: true, now: Date.parse(session.startedAt) + 5_000 });
      core.on("get_live_transcript", null);
      setup({ recording: { state: "recording", session } });
      expect(await screen.findByText(/^Recording · 00:0\d$/)).toBeInTheDocument();

      setPageVisibility("hidden");
      act(() => {
        vi.advanceTimersByTime(60_000);
      });
      expect(screen.getByText(/^Recording · 00:0\d$/)).toBeInTheDocument();

      setPageVisibility("visible");
      expect(screen.getByText(/^Recording · 01:0\d$/)).toBeInTheDocument();
    });

    it("when the window is shown again, it catches up with the core's transcript", async () => {
      const { user } = setup();
      await startRecording(user);
      sendSegment(segment("system-0", "Buenos días a todos."), true);
      // Its sentence will come out empty, and the page never gets the removal.
      sendSegment(segment("mic-1", "vale ent"), false);

      setPageVisibility("hidden");
      // They arrive after the core's copy below was taken.
      sendSegment(segment("mic-4", "Perfecto."), true);
      sendSegment(segment("system-5", "y lue"), false);
      core.on("get_live_transcript", {
        meetingId: session.meetingId,
        segments: [
          segment("system-0", "Buenos días a todos."),
          segment("mic-2", "Empezamos por el presupuesto."),
          segment("system-3", "De acuerdo."),
        ],
      });
      setPageVisibility("visible");

      // The copy's latest sentences start at 6 s (mic) and 9 s (system): "vale ent" (3 s,
      // mic) is older and goes; "Perfecto." (12 s) and "y lue" (15 s) are newer and stay.
      await waitFor(() => expect(lines()).toHaveLength(5));
      expect(lines()[0]).toHaveTextContent("Buenos días a todos.");
      expect(lines()[1]).toHaveTextContent("Empezamos por el presupuesto.");
      expect(lines()[2]).toHaveTextContent("De acuerdo.");
      expect(lines()[3]).toHaveTextContent("Perfecto.");
      expect(lines()[4]).toHaveTextContent("y lue");
      expect(lines()[4]).toHaveClass("draft");
      expect(screen.queryByText("vale ent")).toBeNull();
      expect(core.callsTo("get_live_transcript")).toHaveLength(1);
    });

    it("it ignores the core's transcript of another recording", async () => {
      const { user } = setup();
      await startRecording(user);
      sendSegment(segment("system-0", "Buenos días a todos."), true);
      core.on("get_live_transcript", { meetingId: "otra-reunion", segments: [segment("mic-1", "Esto es de otra reunión.")] });

      setPageVisibility("hidden");
      setPageVisibility("visible");
      await waitFor(() => expect(core.callsTo("get_live_transcript")).toHaveLength(1));
      // Lets the answer arrive.
      await act(() => new Promise((resolve) => setTimeout(resolve, 0)));

      expect(lines()).toHaveLength(1);
      expect(lines()[0]).toHaveTextContent("Buenos días a todos.");
    });

    it("a sentence marked as echo after the core's copy was taken stays hidden", async () => {
      const { user } = setup();
      await startRecording(user);
      sendSegment(segment("mic-0", "Buenos días a todos."), true);
      sendSegment(segment("system-1", "Buenos días a todos."), true);

      setPageVisibility("hidden");
      // The core's copy has the mic sentence as it was before the mark.
      sendSegment(segment("mic-0", "Buenos días a todos.", { echo: true }), true);
      core.on("get_live_transcript", {
        meetingId: session.meetingId,
        segments: [segment("mic-0", "Buenos días a todos."), segment("system-1", "Buenos días a todos."), segment("mic-2", "Empezamos.")],
      });
      setPageVisibility("visible");

      // "Empezamos." only comes in the copy, so the view has caught up.
      expect(await screen.findByText("Empezamos.")).toBeInTheDocument();
      expect(lines()).toHaveLength(2);
      expect(lines()[0]).toHaveTextContent("Others");
    });

    it("a sentence that came after the core's copy stays, in its place, whatever the other channel has", async () => {
      const { user } = setup();
      await startRecording(user);

      setPageVisibility("hidden");
      // Both talk at once: the mic sentence starts at 6 s, before the copy's latest system
      // sentence (9 s), but it was transcribed after the core's copy was taken.
      sendSegment(segment("mic-2", "Empezamos por el presupuesto."), true);
      core.on("get_live_transcript", {
        meetingId: session.meetingId,
        segments: [segment("mic-0", "Buenos días a todos."), segment("system-3", "De acuerdo.")],
      });
      setPageVisibility("visible");

      // Only the copy's latest on the same channel (0 s, mic) counts, and the result is in order.
      await waitFor(() => expect(lines()).toHaveLength(3));
      expect(lines()[0]).toHaveTextContent("Buenos días a todos.");
      expect(lines()[1]).toHaveTextContent("Empezamos por el presupuesto.");
      expect(lines()[2]).toHaveTextContent("De acuerdo.");
    });
  });
});
