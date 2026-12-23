import { act, render, screen, waitFor } from "@testing-library/react";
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

describe("Start cards (D92)", () => {
  const idle = { state: "idle", session: null };

  function renderList({
    section = "transcripts" as "transcripts" | "notes",
    list = [] as unknown,
    shortcut = "Ctrl+⌥+J" as string | null,
    status = idle as unknown,
    platform = "macos",
  } = {}) {
    core
      .on("list_meetings", list)
      .on("import_extensions", ["m4a", "mp3", "wav"])
      .on("get_recording_status", status);
    const onOpen = vi.fn();
    const onRecord = vi.fn();
    const onShowNotes = vi.fn();
    render(
      <MeetingsView
        section={section}
        quickNoteShortcut={shortcut ?? undefined}
        onOpen={onOpen}
        onRecord={onRecord}
        onShowNotes={onShowNotes}
        platform={platform}
      />,
    );
    return { onOpen, onRecord, onShowNotes, user: userEvent.setup() };
  }

  const cardTitles = () => screen.getAllByRole("heading", { level: 3 }).map((h) => h.textContent);

  it("an empty Transcripts list shows four cards instead of the one-line message", async () => {
    renderList();
    expect(await screen.findByText("No transcripts yet. Start with one of these:")).toBeInTheDocument();
    expect(cardTitles()).toEqual([
      "Record a meeting",
      "Import an audio file",
      "Transcribe a video or podcast",
      "Take a quick note",
    ]);
    // Not the app's default shortcut, so a hard-coded one fails.
    expect(screen.getByText("From any app: Ctrl+⌥+J")).toBeInTheDocument();
    expect(screen.queryByRole("searchbox")).not.toBeInTheDocument();
  });

  it("on Linux, where the core cannot import from a URL, there is no card for it", async () => {
    renderList({ platform: "linux" });
    await screen.findByText("No transcripts yet. Start with one of these:");
    expect(cardTitles()).toEqual(["Record a meeting", "Import an audio file", "Take a quick note"]);
  });

  it("on Windows, the four cards show", async () => {
    renderList({ platform: "windows" });
    await screen.findByText("No transcripts yet. Start with one of these:");
    expect(cardTitles()).toHaveLength(4);
    expect(cardTitles()).toContain("Transcribe a video or podcast");
  });

  it("without a shortcut, the quick note card has no shortcut line", async () => {
    renderList({ shortcut: null });
    await screen.findByText("No transcripts yet. Start with one of these:");
    expect(screen.queryByText(/From any app/)).not.toBeInTheDocument();
  });

  it("Go to Recording calls onRecord, and nothing else", async () => {
    const { user, onRecord, onShowNotes } = renderList();
    await user.click(await screen.findByRole("button", { name: "Go to Recording" }));
    expect(onRecord).toHaveBeenCalledTimes(1);
    expect(onShowNotes).not.toHaveBeenCalled();
    expect(core.callsTo("toggle_quick_note")).toEqual([]);
  });

  it("Choose a file imports the chosen file and opens it, as Import audio does", async () => {
    const { user, onOpen } = renderList();
    core.on("plugin:dialog|open", "/Users/demo/Voice memo.m4a").on("import_audio", "2026-12-10_120000");
    await user.click(await screen.findByRole("button", { name: "Choose a file" }));
    await waitFor(() => expect(onOpen).toHaveBeenCalledWith("2026-12-10_120000"));
    expect(core.callsTo("plugin:dialog|open")[0]).toMatchObject({
      options: { multiple: false, filters: [{ name: "Audio", extensions: ["m4a", "mp3", "wav"] }] },
    });
    expect(core.callsTo("import_audio")).toEqual([{ path: "/Users/demo/Voice memo.m4a" }]);
  });

  it("while an import runs, the cards cannot start another one", async () => {
    const { user, onOpen } = renderList();
    let finish: (id: string) => void = () => undefined;
    core
      .on("plugin:dialog|open", "/Users/demo/Voice memo.m4a")
      .on("import_audio", () => new Promise<string>((resolve) => (finish = resolve)));
    await user.click(await screen.findByRole("button", { name: "Choose a file" }));
    // The list is still empty, so the cards stay, next to the import's progress.
    expect(await screen.findByRole("status")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Choose a file" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Paste a link" })).toBeDisabled();
    finish("2026-12-10_120000");
    await waitFor(() => expect(onOpen).toHaveBeenCalledWith("2026-12-10_120000"));
    expect(core.callsTo("import_audio")).toHaveLength(1);
  });

  it("Paste a link opens the address field with the cursor in it, and keeps it open", async () => {
    const { user } = renderList();
    await user.click(await screen.findByRole("button", { name: "Paste a link" }));
    expect(screen.getByLabelText("Video or podcast address")).toHaveFocus();
    // Again, with the field open: it stays open (a toggle would close it) and gets the cursor back.
    await user.click(screen.getByRole("button", { name: "Paste a link" }));
    expect(screen.getByLabelText("Video or podcast address")).toHaveFocus();
  });

  it("the quick note card starts a note, then shows the Notes list", async () => {
    const { user, onShowNotes } = renderList();
    core.on("toggle_quick_note", { action: "started", meetingId: "2026-12-10_120000" });
    await user.click(await screen.findByRole("button", { name: "Quick note" }));
    await waitFor(() => expect(onShowNotes).toHaveBeenCalledTimes(1));
    expect(core.callsTo("toggle_quick_note")).toHaveLength(1);
  });

  it("with a quick note being recorded, the card finishes it and shows the Notes list", async () => {
    const recordingNote = {
      state: "recording",
      session: {
        meetingId: "2026-12-10_120000",
        kind: "note",
        title: "Quick note 2026-12-10 12:00",
        startedAt: "2026-12-10T12:00:00+01:00",
        sources: [],
        warnings: [],
      },
      quickNote: null,
    };
    const { user, onShowNotes } = renderList({ status: recordingNote });
    core.on("toggle_quick_note", { action: "saved", meetingId: "2026-12-10_120000" });
    await user.click(await screen.findByRole("button", { name: "Finish note" }));
    await waitFor(() => expect(onShowNotes).toHaveBeenCalledTimes(1));
    expect(core.callsTo("toggle_quick_note")).toHaveLength(1);
  });

  it("when the quick note cannot start, the error shows and the list stays", async () => {
    const { user, onShowNotes } = renderList();
    core.on("toggle_quick_note", () => Promise.reject("The transcription model is still loading"));
    await user.click(await screen.findByRole("button", { name: "Quick note" }));
    expect(await screen.findByText("The transcription model is still loading")).toBeInTheDocument();
    expect(onShowNotes).not.toHaveBeenCalled();
  });

  it("with only notes saved, the Transcripts list still shows the cards", async () => {
    renderList({ list: [summary("c", "Writing a good prompt", { kind: "note" })] });
    expect(await screen.findByRole("heading", { level: 3, name: "Record a meeting" })).toBeInTheDocument();
  });

  it("a transcript replaces the cards", async () => {
    renderList({ list: [summary("a", "Team daily", { kind: "meeting" })] });
    expect(await screen.findByText("Team daily")).toBeInTheDocument();
    expect(screen.queryByRole("heading", { level: 3 })).not.toBeInTheDocument();
    expect(screen.getByRole("searchbox")).toBeInTheDocument();
  });

  it("a search with no match keeps the one-line message, without cards", async () => {
    const { user } = renderList({
      list: ({ query }: Record<string, unknown>) => (query ? [] : [summary("a", "Team daily", { kind: "meeting" })]),
    });
    await user.type(await screen.findByRole("searchbox"), "zzz");
    expect(await screen.findByText("No transcript matches the search.")).toBeInTheDocument();
    expect(screen.queryByRole("heading", { level: 3 })).not.toBeInTheDocument();
  });

  /**
   * A list with one transcript, where "zzz" finds nothing. After `hold()`, the answer to an
   * empty search (`query: null` for the core) waits until the test calls `answer` or `fail`.
   */
  function searchable(section: "transcripts" | "notes" = "transcripts") {
    const kind = section === "notes" ? "note" : "meeting";
    let held = false;
    let answer: (list: MeetingSummary[]) => void = () => undefined;
    let fail: (error: string) => void = () => undefined;
    const list = ({ query }: Record<string, unknown>) => {
      if (query) return [];
      if (!held) return [summary("a", "Team daily", { kind })];
      return new Promise<MeetingSummary[]>((resolve, reject) => {
        answer = resolve;
        fail = reject;
      });
    };
    const searches = (query: string | null) => core.callsTo("list_meetings").filter((c) => c.query === query).length;
    return {
      ...renderList({ section, list }),
      hold: () => (held = true),
      answer: (meetings: MeetingSummary[]) => act(async () => answer(meetings)),
      fail: (error: string) => act(async () => fail(error)),
      searches,
    };
  }

  for (const [section, noMatch] of [
    ["transcripts", "No transcript matches the search."],
    ["notes", "No note matches the search."],
  ] as const) {
    it(`clearing a search with no match keeps the search field while the list loads (${section})`, async () => {
      const { user, hold, searches } = searchable(section);
      const field = await screen.findByRole("searchbox");
      await user.type(field, "zzz");
      expect(await screen.findByText(noMatch)).toBeInTheDocument();

      hold();
      await user.clear(field);
      await waitFor(() => expect(searches(null)).toBe(2));
      // The empty search has no answer yet: the screen still shows the last one, not the start cards.
      expect(screen.queryByRole("heading", { level: 3 })).not.toBeInTheDocument();
      expect(screen.getByText(noMatch)).toBeInTheDocument();
      // The same field, with the cursor in it: what is typed next is kept.
      expect(screen.getByRole("searchbox")).toBe(field);
      expect(field).toHaveFocus();
      await user.keyboard("daily");
      expect(field).toHaveValue("daily");
      await waitFor(() => expect(searches("daily")).toBe(1));
    });
  }

  it("after a cleared search, the cards show once the empty answer arrives", async () => {
    const { user, hold, answer, searches } = searchable();
    const field = await screen.findByRole("searchbox");
    await user.type(field, "zzz");
    await screen.findByText("No transcript matches the search.");
    hold();
    await user.clear(field);
    await waitFor(() => expect(searches(null)).toBe(2));
    expect(screen.queryByRole("heading", { level: 3 })).not.toBeInTheDocument();

    // The last transcript was deleted meanwhile.
    await answer([]);
    expect(cardTitles()).toHaveLength(4);
    expect(screen.queryByRole("searchbox")).not.toBeInTheDocument();
  });

  it("an empty answer that arrives after typing on is dropped: no cards, and the search field stays", async () => {
    const { user, hold, answer, searches } = searchable();
    const field = await screen.findByRole("searchbox");
    await user.type(field, "zzz");
    await screen.findByText("No transcript matches the search.");
    hold();
    await user.clear(field);
    await waitFor(() => expect(searches(null)).toBe(2));

    // It answers the cleared search, but "d" is already typed: showing it would take the field away.
    await user.keyboard("d");
    await answer([]);
    expect(screen.queryByRole("heading", { level: 3 })).not.toBeInTheDocument();
    expect(screen.getByRole("searchbox")).toBe(field);
    expect(field).toHaveFocus();
    await user.keyboard("aily");
    expect(field).toHaveValue("daily");
    await waitFor(() => expect(searches("daily")).toBe(1));
  });

  it("when the list cannot be loaded after a cleared search, the error shows, not the cards", async () => {
    const { user, hold, fail, searches } = searchable();
    const field = await screen.findByRole("searchbox");
    await user.type(field, "zzz");
    await screen.findByText("No transcript matches the search.");
    hold();
    await user.clear(field);
    await waitFor(() => expect(searches(null)).toBe(2));
    await fail("The transcripts folder cannot be read");
    expect(screen.getByText("The transcripts folder cannot be read")).toBeInTheDocument();
    expect(screen.queryByRole("heading", { level: 3 })).not.toBeInTheDocument();
  });

  it("deleting the last transcript shows the cards, but not during a search", async () => {
    let saved = [summary("a", "Team daily", { kind: "meeting" })];
    const { user } = renderList({ list: () => saved });
    const field = await screen.findByRole("searchbox");
    await user.type(field, "daily");
    await waitFor(() => expect(core.callsTo("list_meetings").some((c) => c.query === "daily")).toBe(true));

    saved = [];
    core.emit(EVENTS.meetingsChanged, null);
    expect(await screen.findByText("No transcript matches the search.")).toBeInTheDocument();
    expect(screen.queryByRole("heading", { level: 3 })).not.toBeInTheDocument();
    expect(field).toHaveFocus();

    saved = [summary("b", "Weekly review", { kind: "meeting" })];
    await user.clear(field);
    expect(await screen.findByText("Weekly review")).toBeInTheDocument();
    saved = [];
    core.emit(EVENTS.meetingsChanged, null);
    await waitFor(() => expect(cardTitles()).toHaveLength(4));
  });

  it("an empty Notes list shows only the quick note card, with the only Quick note button", async () => {
    const { user, onShowNotes } = renderList({
      section: "notes",
      list: [summary("a", "Team daily", { kind: "meeting" })],
    });
    expect(await screen.findByText("No notes yet.")).toBeInTheDocument();
    expect(cardTitles()).toEqual(["Take a quick note"]);
    expect(screen.getAllByRole("button", { name: "Quick note" })).toHaveLength(1);
    core.on("toggle_quick_note", { action: "started", meetingId: "2026-12-10_120000" });
    await user.click(screen.getByRole("button", { name: "Quick note" }));
    // Enabled again once the toggle has finished, `onToggled` included.
    await waitFor(() => expect(screen.getByRole("button", { name: "Quick note" })).toBeEnabled());
    expect(core.callsTo("toggle_quick_note")).toHaveLength(1);
    expect(onShowNotes).not.toHaveBeenCalled();
  });
});
