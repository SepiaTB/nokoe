import { render, screen, within } from "@testing-library/react";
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

describe("Grabación", () => {
  it("pide descargar el modelo si todavía no está", async () => {
    setup({ modelReady: false });
    expect(await screen.findByRole("button", { name: "Descargar modelo" })).toBeInTheDocument();
  });

  it("el borrador se sustituye por la frase final", async () => {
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

  it("no enseña el eco ni las frases de otra reunión", async () => {
    const { user } = setup();
    await startRecording(user);

    sendSegment(segment("system-0", "Buenos días a todos."), true);
    sendSegment(segment("mic-0", "buenos días a todos", { echo: true }), true);
    sendSegment(segment("mic-1", "Esto es de otra reunión."), true, "otra-reunion");

    expect(lines()).toHaveLength(1);
    expect(lines()[0]).toHaveTextContent("Otros");
  });

  it("una frase que pasa a ser eco desaparece", async () => {
    const { user } = setup();
    await startRecording(user);

    sendSegment(segment("mic-0", "vale entonces lo cerramos"), true);
    expect(lines()).toHaveLength(1);
    sendSegment(segment("mic-0", "vale entonces lo cerramos", { echo: true }), true);

    expect(lines()).toHaveLength(0);
  });

  it("al parar quita los borradores sin confirmar y permite abrir la reunión", async () => {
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

  it("una grabación empezada con el atajo limpia la vista anterior", async () => {
    const { user } = setup();
    await startRecording(user);
    sendSegment(segment("system-0", "Frase de la reunión anterior."), true);
    core.emit(EVENTS.recordingState, { state: "idle", session: null });

    core.emit(EVENTS.recordingState, { state: "recording", session: { ...session, meetingId: "nueva" } });

    expect(lines()).toHaveLength(0);
  });
});
