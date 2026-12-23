import { act, render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import App from "./App";
import { EVENTS } from "./api";
import { core } from "./test/core";
import { meeting, quickNote, settings, templates } from "./test/fixtures";

function setup({ appLanguage = "", systemLanguage = "en", setupDone = true, platform = "macos" } = {}) {
  core
    .on("get_app_info", {
      name: "Nokoe",
      version: "0.3.0",
      toggleShortcut: "Ctrl+⌥+N",
      recordShortcut: "Ctrl+⌥+R",
      quickNoteShortcut: "Ctrl+⌥+K",
      meetingsDir: "/tmp/reuniones",
      logsDir: "/tmp/logs",
      systemLanguage,
      platform,
    })
    .on("get_model_status", { ready: true, totalBytes: 1, missingBytes: 0, dir: "/m" })
    .on("get_engine_status", { state: "ready", engineName: "Parakeet", error: null })
    .on("get_recording_status", { state: "idle", session: null })
    .on("get_settings", { ...settings, appLanguage, setupDone })
    .on("save_settings", ({ settings: s }) => s)
    .on("list_speech_models", [])
    .on("list_meeting_apps", [])
    .on("list_connectors", [])
    .on("get_secrets_status", { "anthropic-api-key": false, "openai-api-key": false })
    .on("list_meetings", [])
    .on("get_meeting", meeting());
  render(<App />);
}

describe("Menu bar icon menu", () => {
  it("\"Settings…\" opens the settings tab", async () => {
    setup();
    await screen.findByRole("button", { name: "Start recording" });

    core.emit(EVENTS.navigate, { view: "settings", meetingId: null });

    expect(await screen.findByRole("switch", { name: "Generate notes with AI" })).toBeInTheDocument();
  });

  it("a recent meeting opens its detail view", async () => {
    setup();
    await screen.findByRole("button", { name: "Start recording" });

    core.emit(EVENTS.navigate, { view: "meeting", meetingId: "2026-12-03_100000" });

    expect(await screen.findByRole("heading", { name: "Reunión del 03/12/2026 10:00" })).toBeInTheDocument();
  });

  it("a recent quick note opens in the Notes section", async () => {
    setup();
    core.on("get_meeting", quickNote());
    await screen.findByRole("button", { name: "Start recording" });

    core.emit(EVENTS.navigate, { view: "note", meetingId: "2026-12-04_090500" });

    expect(await screen.findByRole("heading", { name: "Quick note 2026-12-04 09:05" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "← Notes" })).toBeInTheDocument();
    expect(within(screen.getByRole("navigation", { name: "Sections" })).getByRole("button", { name: "Notes" })).toHaveAttribute(
      "aria-current",
      "page",
    );
  });

  it("\"See all\" in the notes submenu shows the list of notes", async () => {
    setup();
    await screen.findByRole("button", { name: "Start recording" });

    core.emit(EVENTS.navigate, { view: "notes", meetingId: null });

    expect(await screen.findByText(/No notes yet/)).toBeInTheDocument();
  });

  it("the status bar shows the model and the version", async () => {
    setup();
    expect(await screen.findByText("v0.3.0")).toBeInTheDocument();
    expect(await screen.findByRole("button", { name: /Parakeet v3/ })).toBeInTheDocument();
  });

  it("the sidebar opens every section, including About", async () => {
    setup();
    core.on("plugin:autostart|is_enabled", false);
    const { default: userEvent } = await import("@testing-library/user-event");
    const user = userEvent.setup();
    const nav = await screen.findByRole("navigation", { name: "Sections" });

    await user.click(within(nav).getByRole("button", { name: "About" }));
    expect(await screen.findByText("/tmp/logs")).toBeInTheDocument();
    expect(within(nav).getByRole("button", { name: "About" })).toHaveAttribute("aria-current", "page");

    await user.click(within(nav).getByRole("button", { name: "Transcripts" }));
    expect(await screen.findByText(/No transcripts yet/)).toBeInTheDocument();
  });
});

describe("From one transcript to another in the menu bar icon menu", () => {
  /** Two transcripts or notes, and an AI that answers when the test says so. */
  function setupTwo(section: "meeting" | "note") {
    setup();
    // With notes from before: a quick note without them opens on another tab.
    const base = section === "note" ? quickNote({ notes: "Old notes" }) : meeting({ notes: "Old notes" });
    const detail = (id: string, title: string) => ({ ...base, meta: { ...base.meta, id, title } });
    const details = [detail("2026-12-03_100000", "Alpha"), detail("2026-12-03_120000", "Beta")];
    let finishNotes = () => {};
    core
      .on("get_settings", { ...settings, setupDone: true, notesEnabled: true })
      .on("list_templates", templates)
      .on("get_meeting", ({ id }) => details.find((d) => d.meta.id === id))
      .on("delete_meeting", null)
      .on("generate_notes", () => new Promise((resolve) => (finishNotes = () => resolve("# Alpha notes"))));
    return {
      open: (id: string) => core.emit(EVENTS.navigate, { view: section, meetingId: id }),
      finishNotes: () => act(async () => finishNotes()),
    };
  }

  it.each(["meeting", "note"] as const)("the notes of the first %s do not take over the second", async (section) => {
    const { open, finishNotes } = setupTwo(section);
    const { default: userEvent } = await import("@testing-library/user-event");
    const user = userEvent.setup();
    await screen.findByRole("button", { name: "Start recording" });

    open("2026-12-03_100000");
    await screen.findByRole("heading", { name: "Alpha" });
    const generate = await screen.findByRole("button", { name: /^(Regenerate notes|Clean up again)$/ });
    await waitFor(() => expect(generate).toBeEnabled());
    await user.click(generate);
    open("2026-12-03_120000");
    await screen.findByRole("heading", { name: "Beta" });
    // Beta's notes are not being generated.
    await waitFor(() =>
      expect(screen.getByRole("button", { name: /^(Regenerate notes|Clean up again)$/ })).toBeEnabled(),
    );
    await finishNotes();

    // What is on screen is what the buttons act on.
    expect(screen.getByRole("heading", { name: "Beta" })).toBeInTheDocument();
    expect(screen.queryByRole("heading", { name: "Alpha" })).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Delete" }));
    await user.click(screen.getByRole("button", { name: "Yes, delete" }));
    expect(core.callsTo("delete_meeting")).toEqual([{ id: "2026-12-03_120000" }]);
  });
});

describe("App language", () => {
  it("with no language chosen, follows the system's", async () => {
    setup({ systemLanguage: "es" });

    expect(await screen.findByRole("button", { name: "Empezar a grabar" })).toBeInTheDocument();
    expect(screen.getByRole("navigation", { name: "Secciones" })).toBeInTheDocument();
    expect(document.documentElement.lang).toBe("es");
  });

  it("the language chosen in Settings wins over the system's", async () => {
    setup({ appLanguage: "en", systemLanguage: "es" });

    await screen.findByRole("button", { name: "Start recording" });
    expect(within(screen.getByRole("navigation")).getByRole("button", { name: "Transcripts" })).toBeInTheDocument();
  });
});

describe("First-run setup", () => {
  it("shows the setup when setupDone is false, and enters the app after Skip setup", async () => {
    setup({ setupDone: false });
    const { default: userEvent } = await import("@testing-library/user-event");
    const user = userEvent.setup();

    expect(await screen.findByRole("heading", { name: "Welcome to Nokoe" })).toBeInTheDocument();
    expect(screen.queryByRole("navigation", { name: "Sections" })).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Skip setup" }));
    expect(await screen.findByRole("button", { name: "Start recording" })).toBeInTheDocument();
  });
});

describe("Start cards (D92)", () => {
  it("the empty Transcripts list shows the quick note shortcut, and Go to Recording shows the Recording view", async () => {
    setup();
    const { default: userEvent } = await import("@testing-library/user-event");
    const user = userEvent.setup();
    const nav = await screen.findByRole("navigation", { name: "Sections" });

    await user.click(within(nav).getByRole("button", { name: "Transcripts" }));
    // From `get_app_info`, through App.tsx.
    expect(await screen.findByText("From any app: Ctrl+⌥+K")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Go to Recording" }));
    expect(within(nav).getByRole("button", { name: "Recording" })).toHaveAttribute("aria-current", "page");
    expect(screen.getByRole("button", { name: "Start recording" })).toBeVisible();
  });

  it("Quick note, in the empty Transcripts list, starts a note and shows the Notes list", async () => {
    setup();
    core.on("toggle_quick_note", { action: "started", meetingId: "2026-12-10_120000" });
    const { default: userEvent } = await import("@testing-library/user-event");
    const user = userEvent.setup();
    const nav = await screen.findByRole("navigation", { name: "Sections" });

    await user.click(within(nav).getByRole("button", { name: "Transcripts" }));
    await user.click(await screen.findByRole("button", { name: "Quick note" }));

    expect(await screen.findByText("No notes yet.")).toBeInTheDocument();
    expect(within(nav).getByRole("button", { name: "Notes" })).toHaveAttribute("aria-current", "page");
    expect(core.callsTo("toggle_quick_note")).toHaveLength(1);
  });

  it("on Linux, the empty Transcripts list does not offer to transcribe a video", async () => {
    setup({ platform: "linux" });
    const { default: userEvent } = await import("@testing-library/user-event");
    const user = userEvent.setup();
    const nav = await screen.findByRole("navigation", { name: "Sections" });

    await user.click(within(nav).getByRole("button", { name: "Transcripts" }));
    expect(await screen.findByRole("heading", { level: 3, name: "Import an audio file" })).toBeInTheDocument();
    // The system comes from `get_app_info`, through App.tsx.
    expect(screen.queryByRole("heading", { level: 3, name: "Transcribe a video or podcast" })).not.toBeInTheDocument();
  });
});
