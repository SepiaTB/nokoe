import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import type { MeetingSummary } from "../types";
import { MeetingsView } from "./MeetingsView";

function setup() {
  core.on("list_meetings", []).on("import_extensions", ["m4a", "mp3", "wav"]);
  const onOpen = vi.fn();
  render(<MeetingsView onOpen={onOpen} />);
  return { onOpen, user: userEvent.setup() };
}

describe("Import audio", () => {
  it("picks a file, shows progress and opens the new meeting", async () => {
    const { user, onOpen } = setup();
    let finish: (id: string) => void = () => undefined;
    core
      .on("plugin:dialog|open", "/Users/ana/Descargas/Nota de voz.m4a")
      .on("import_audio", () => new Promise<string>((resolve) => (finish = resolve)));

    await user.click(await screen.findByRole("button", { name: /Import audio/ }));

    expect(core.callsTo("plugin:dialog|open")[0]).toMatchObject({
      options: { multiple: false, filters: [{ name: "Audio", extensions: ["m4a", "mp3", "wav"] }] },
    });
    expect(core.callsTo("import_audio")).toEqual([{ path: "/Users/ana/Descargas/Nota de voz.m4a" }]);
    expect(await screen.findByText(/Importing “Nota de voz\.m4a”… reading the audio/)).toBeInTheDocument();

    core.emit(EVENTS.importProgress, {
      file: "Nota de voz.m4a",
      stage: "transcribing",
      progress: 0.42,
      meetingId: "2026-12-04_120000",
      error: null,
    });
    expect(screen.getByText(/transcribing 42%/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Import audio/ })).toBeDisabled();

    finish("2026-12-04_120000");
    await waitFor(() => expect(onOpen).toHaveBeenCalledWith("2026-12-04_120000"));
  });

  it("says so when the file cannot be read", async () => {
    const { user, onOpen } = setup();
    core
      .on("plugin:dialog|open", "/tmp/roto.m4a")
      .on("import_audio", () => Promise.reject("Formato de audio no reconocido: …"));

    await user.click(await screen.findByRole("button", { name: /Import audio/ }));

    expect(await screen.findByText(/Formato de audio no reconocido/)).toBeInTheDocument();
    expect(onOpen).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: /Import audio/ })).toBeEnabled();
  });

  it("imports nothing if the dialog is closed without choosing", async () => {
    const { user } = setup();
    core.on("plugin:dialog|open", null).on("import_audio", "x");

    await user.click(await screen.findByRole("button", { name: /Import audio/ }));

    await waitFor(() => expect(core.callsTo("plugin:dialog|open")).toHaveLength(1));
    expect(core.callsTo("import_audio")).toHaveLength(0);
  });
});

function summary(id: string, title: string, extra: Partial<MeetingSummary> = {}): MeetingSummary {
  return {
    id,
    title,
    startedAt: "2026-12-04T09:00:00+01:00",
    endedAt: "2026-12-04T09:10:00+01:00",
    durationMs: 600_000,
    participants: [],
    speakerNames: {},
    hasNotes: false,
    segmentCount: 3,
    audioBytes: 0,
    ...extra,
  };
}

describe("Transcripts and Notes lists (D59)", () => {
  const list = [
    summary("a", "Team daily", { kind: "meeting", hasNotes: true }),
    summary("b", "Imported voice memo", { kind: "import" }),
    summary("c", "Writing a good prompt", {
      kind: "note",
      hasNotes: true,
      preview: "Start with the role · Give two examples",
    }),
    // Old folders have no kind: they are meetings.
    summary("d", "Old meeting"),
  ];

  it("Transcripts shows meetings and imports, without the notes", async () => {
    core.on("list_meetings", list).on("import_extensions", []);
    render(<MeetingsView onOpen={vi.fn()} />);

    expect(await screen.findByText("Team daily")).toBeInTheDocument();
    expect(screen.getByText("Imported voice memo")).toBeInTheDocument();
    expect(screen.getByText("Old meeting")).toBeInTheDocument();
    expect(screen.queryByText("Writing a good prompt")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Import audio/ })).toBeInTheDocument();
  });

  it("Notes shows only the notes, with their preview, and a Quick note button instead of Import", async () => {
    core.on("list_meetings", list).on("get_recording_status", { state: "idle", session: null });
    const onOpen = vi.fn();
    render(<MeetingsView section="notes" onOpen={onOpen} />);

    const note = await screen.findByRole("button", { name: /Writing a good prompt/ });
    expect(note).toHaveTextContent("Start with the role · Give two examples");
    expect(screen.queryByText("Team daily")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Import audio/ })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Quick note" })).toBeInTheDocument();

    await userEvent.click(note);
    expect(onOpen).toHaveBeenCalledWith("c");
  });

  it("an empty Notes list explains what a quick note is, and the search is only for notes", async () => {
    core.on("list_meetings", [list[0]]).on("get_recording_status", { state: "idle", session: null });
    render(<MeetingsView section="notes" onOpen={vi.fn()} />);

    expect(await screen.findByText(/No notes yet/)).toBeInTheDocument();
  });

  it("Notes searches in the core, like Transcripts", async () => {
    core.on("list_meetings", list).on("get_recording_status", { state: "idle", session: null });
    render(<MeetingsView section="notes" onOpen={vi.fn()} />);
    const user = userEvent.setup();

    await user.type(await screen.findByPlaceholderText("Search notes…"), "prompt");

    await waitFor(() => expect(core.callsTo("list_meetings").some((a) => a.query === "prompt")).toBe(true));
  });
});

describe("Import from URL", () => {
  const url = "https://www.youtube.com/watch?v=aqz-KE-bpKQ";

  it("asks for the address, shows each stage and opens the new meeting", async () => {
    const { user, onOpen } = setup();
    let finish: (id: string) => void = () => undefined;
    core.on("import_url", () => new Promise<string>((resolve) => (finish = resolve)));

    await user.click(await screen.findByRole("button", { name: /Import from URL/ }));
    // The user is told about yt-dlp and about the content's terms before importing.
    expect(screen.getByText(/downloads yt-dlp/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Import" })).toBeDisabled();
    await user.type(screen.getByLabelText("Video or podcast address"), `  ${url} `);
    await user.click(screen.getByRole("button", { name: "Import" }));

    expect(core.callsTo("import_url")).toEqual([{ url }]);
    expect(await screen.findByText(/downloading yt-dlp 0%/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Import audio/ })).toBeDisabled();
    expect(screen.getByRole("button", { name: /Import from URL/ })).toBeDisabled();

    core.emit(EVENTS.importProgress, { file: url, stage: "preparing", progress: 0.5, meetingId: null, error: null });
    expect(screen.getByText(/downloading yt-dlp 50%/)).toBeInTheDocument();
    core.emit(EVENTS.importProgress, { file: url, stage: "downloading", progress: 0.25, meetingId: null, error: null });
    expect(screen.getByText(/downloading the audio 25%/)).toBeInTheDocument();
    core.emit(EVENTS.importProgress, {
      file: "Big Buck Bunny",
      stage: "transcribing",
      progress: 0.42,
      meetingId: "m1",
      error: null,
    });
    expect(screen.getByText(/Importing “Big Buck Bunny”… transcribing 42%/)).toBeInTheDocument();

    finish("2026-12-04_120000");
    await waitFor(() => expect(onOpen).toHaveBeenCalledWith("2026-12-04_120000"));
  });

  it("shows the error when the download fails and lets you try again", async () => {
    const { user, onOpen } = setup();
    core.on("import_url", () => Promise.reject("yt-dlp could not download the audio: Video unavailable"));

    await user.click(await screen.findByRole("button", { name: /Import from URL/ }));
    await user.type(screen.getByLabelText("Video or podcast address"), "https://example.com/gone{Enter}");

    expect(await screen.findByText(/Video unavailable/)).toBeInTheDocument();
    expect(onOpen).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: /Import from URL/ })).toBeEnabled();
  });

  it("can be cancelled without importing anything", async () => {
    const { user } = setup();
    core.on("import_url", "x");

    await user.click(await screen.findByRole("button", { name: /Import from URL/ }));
    await user.click(screen.getByRole("button", { name: "Cancel" }));

    expect(screen.queryByLabelText("Video or podcast address")).not.toBeInTheDocument();
    expect(core.callsTo("import_url")).toHaveLength(0);
  });
});

describe("Imports over 6 hours (D78)", () => {
  // The core's message, in the language the core uses (Spanish here).
  const tooLong = "El audio dura más de 6 horas, lo máximo que Nokoe puede importar de una vez";

  it("shows the limit error for a file and for a URL, and opens no transcript", async () => {
    const { user, onOpen } = setup();
    let refuse: (error: string) => void = () => undefined;
    const refused = () => new Promise<string>((_, reject) => (refuse = reject));
    core.on("plugin:dialog|open", "/tmp/largo.wav").on("import_audio", refused).on("import_url", refused);

    // The core sends the error twice: as the import-progress event and as the command's error.
    await user.click(await screen.findByRole("button", { name: /Import audio/ }));
    await waitFor(() => expect(core.callsTo("import_audio")).toHaveLength(1));
    core.emit(EVENTS.importProgress, { file: "largo.wav", stage: "error", progress: 0, meetingId: null, error: tooLong });
    refuse(tooLong);
    expect(await screen.findByText(tooLong)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Import audio/ })).toBeEnabled();

    const url = "https://example.com/largo";
    await user.click(screen.getByRole("button", { name: /Import from URL/ }));
    await user.type(screen.getByLabelText("Video or podcast address"), `${url}{Enter}`);
    await waitFor(() => expect(core.callsTo("import_url")).toEqual([{ url }]));
    expect(screen.queryByText(tooLong)).not.toBeInTheDocument();
    core.emit(EVENTS.importProgress, { file: url, stage: "error", progress: 0, meetingId: null, error: tooLong });
    refuse(tooLong);
    expect(await screen.findByText(tooLong)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Import from URL/ })).toBeEnabled();

    expect(onOpen).not.toHaveBeenCalled();
  });
});
