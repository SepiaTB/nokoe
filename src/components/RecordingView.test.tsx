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
  render(<RecordingView info={null} onOpenMeeting={onOpenMeeting} />);
  return { onOpenMeeting, user: userEvent.setup() };
}

function sendSegment(s: Segment, isFinal: boolean, meetingId = session.meetingId) {
  core.emit(EVENTS.transcriptSegment, { meetingId, segment: s, isFinal });
}

async function startRecording(user: ReturnType<typeof userEvent.setup>) {
  await user.click(await screen.findByRole("button", { name: "Empezar a grabar" }));
  await screen.findByRole("button", { name: "Parar" });
}

const lines = () => within(screen.getByLabelText("Transcripción")).queryAllByRole("listitem");

describe("Recording", () => {
  it("asks to download the model if it is not there yet", async () => {
    setup({ modelReady: false });
    expect(await screen.findByRole("button", { name: "Descargar modelo" })).toBeInTheDocument();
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
    expect(lines()[0]).toHaveTextContent("Otros");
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

    await user.click(screen.getByRole("button", { name: "Parar" }));
    core.emit(EVENTS.recordingState, { state: "idle", session: null });

    expect(lines()).toHaveLength(1);
    await user.click(await screen.findByRole("button", { name: "Ver reunión" }));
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
    const box = screen.getByLabelText("Transcripción");
    layout(box, { scrollTop: 700 });

    sendSegment(segment("system-0", "Una frase nueva."), true);

    expect(box.scrollTop).toBe(1_000);
    expect(screen.queryByRole("button", { name: /Ver lo último/ })).not.toBeInTheDocument();
  });

  it("if you scrolled up to read, stays put and offers \"Ver lo último\"", async () => {
    const { user } = setup();
    await startRecording(user);
    const box = screen.getByLabelText("Transcripción");
    layout(box, { scrollTop: 100 });

    sendSegment(segment("system-0", "Una frase nueva."), true);

    expect(box.scrollTop).toBe(100);
    await user.click(screen.getByRole("button", { name: /Ver lo último/ }));
    expect(box.scrollTop).toBe(1_000);
    expect(screen.queryByRole("button", { name: /Ver lo último/ })).not.toBeInTheDocument();
  });

  it("lets you add the meeting participants while recording", async () => {
    const { user } = setup();
    core.on("set_participants", ({ participants }) => ({ participants }));
    expect(screen.queryByLabelText("Participantes (opcional)")).not.toBeInTheDocument();
    await startRecording(user);

    await user.type(screen.getByLabelText("Participantes (opcional)"), "Ana{Enter}");

    expect(core.callsTo("set_participants")).toEqual([{ id: session.meetingId, participants: ["Ana"] }]);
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
