import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../../api";
import { CONNECTORS } from "../../dev/connectors";
import { core } from "../../test/core";
import { settings as defaults } from "../../test/fixtures";
import type { AppInfo, MeetingAppInfo, Settings, SpeechModelInfo } from "../../types";
import { SetupWizard } from "./SetupWizard";

const MODELS: SpeechModelInfo[] = [
  {
    id: "parakeet-v3",
    name: "Parakeet v3",
    description: "Fastest in 25 European languages",
    engine: "parakeet",
    grades: [],
    languages: ["es", "en", "fr", "de", "it", "pt", "nl"],
    speed: 4,
    sizeBytes: 670_384_103,
    downloaded: false,
    available: true,
    cpuOnly: false,
    tag: null,
  },
  {
    id: "whisper-large-v3-turbo",
    name: "Whisper Large v3 Turbo",
    description: "Almost 100 languages, Catalan included",
    engine: "whisper",
    grades: [],
    languages: ["es", "en", "ca", "eu", "gl", "fr", "de", "it", "pt"],
    speed: 3,
    sizeBytes: 574_041_195,
    downloaded: false,
    available: true,
    cpuOnly: false,
    tag: "Recommended",
  },
];

function appInfo(platform = "macos"): AppInfo {
  return {
    name: "Nokoe",
    version: "0.25.0",
    toggleShortcut: "Ctrl+⌥+N",
    recordShortcut: "Ctrl+⌥+R",
    // Not the app's default shortcut, so a hard-coded one on the last page fails test 1.
    quickNoteShortcut: "Ctrl+⌥+J",
    meetingsDir: "/tmp/meetings",
    logsDir: "/tmp/logs",
    systemLanguage: "en",
    platform,
  };
}

function setup({
  platform = "macos",
  meetingApps = [{ id: "teams", name: "Microsoft Teams" }] as MeetingAppInfo[],
  overrides = {} as Partial<Settings>,
} = {}) {
  let saved: Settings = { ...defaults, setupDone: false, ...overrides };
  const models = MODELS.map((m) => ({ ...m }));
  const onDone = vi.fn();
  core
    .on("get_settings", () => saved)
    .on("save_settings", ({ settings }) => {
      saved = settings as Settings;
      return saved;
    })
    .on("list_speech_models", () => models)
    .on("list_meeting_apps", meetingApps)
    .on("list_connectors", CONNECTORS)
    .on("get_secrets_status", { "anthropic-api-key": false, "openai-api-key": false })
    .on("check_notes_provider", { status: "ok", message: "", models: [] });

  render(<SetupWizard info={appInfo(platform)} onDone={onDone} />);
  return {
    saved: () => saved,
    models,
    onDone,
    user: userEvent.setup(),
  };
}

describe("SetupWizard", () => {
  it("macOS with one meeting app steps through all 5 steps, then the last page, and finishes", async () => {
    const { user, saved, onDone } = setup();

    expect(await screen.findByText("Step 1 of 5")).toBeInTheDocument();
    expect(screen.getByRole("heading", { level: 2, name: "Language" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "Your languages" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "Microphone and system audio" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "AI notes" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "Meeting detection" })).toBeInTheDocument();

    // The last step: still counted, with Skip setup, and Next instead of Start using Nokoe.
    expect(screen.getByText("Step 5 of 5")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Skip setup" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Start using Nokoe" })).not.toBeInTheDocument();

    // The last page (D92) asks nothing: no step line, no Skip setup and no Next.
    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "What else Nokoe does" })).toBeInTheDocument();
    expect(screen.queryByText(/^Step \d+ of \d+$/)).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Skip setup" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Next" })).not.toBeInTheDocument();
    expect(screen.getAllByRole("listitem")).toHaveLength(6);
    expect(screen.getByText("Meeting detection")).toBeInTheDocument();
    expect(screen.getByText(/press Ctrl\+⌥\+J from any app/)).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Back" }));
    expect(screen.getByRole("heading", { level: 2, name: "Meeting detection" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Next" }));

    await user.click(screen.getByRole("button", { name: "Start using Nokoe" }));
    await waitFor(() => expect(onDone).toHaveBeenCalled());
    expect(saved().setupDone).toBe(true);
  });

  it("Windows with no meeting apps has 3 steps and skips permissions and detection", async () => {
    const { user } = setup({ platform: "windows", meetingApps: [] });
    const noPermissions = () =>
      expect(screen.queryByRole("heading", { name: "Microphone and system audio" })).not.toBeInTheDocument();

    expect(await screen.findByText("Step 1 of 3")).toBeInTheDocument();
    noPermissions();
    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "Your languages" })).toBeInTheDocument();
    noPermissions();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "AI notes" })).toBeInTheDocument();
    noPermissions();
    expect(screen.getByRole("button", { name: "Skip setup" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "What else Nokoe does" })).toBeInTheDocument();
    expect(screen.getAllByRole("listitem")).toHaveLength(5);
    expect(screen.queryByText("Meeting detection")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Start using Nokoe" })).toBeInTheDocument();
  });

  it("Windows with meeting apps has 4 steps, and its last page lists meeting detection", async () => {
    const { user } = setup({ platform: "windows" });
    await screen.findByText("Step 1 of 4");
    for (let i = 0; i < 3; i++) await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 4 of 4")).toBeInTheDocument();
    expect(screen.getByRole("heading", { level: 2, name: "Meeting detection" })).toBeInTheDocument();
    expect(screen.getByRole("switch", { name: "Offer to record meetings" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getAllByRole("listitem")).toHaveLength(6);
    expect(screen.getByText("Settings → Meeting detection")).toBeInTheDocument();
  });

  it("Linux's last page has no videos and podcasts", async () => {
    const { user } = setup({ platform: "linux", meetingApps: [] });
    await screen.findByText("Step 1 of 3");
    for (let i = 0; i < 3; i++) await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "What else Nokoe does" })).toBeInTheDocument();
    expect(screen.getAllByRole("listitem")).toHaveLength(4);
    expect(screen.queryByText("Videos and podcasts")).not.toBeInTheDocument();
  });

  it("each step opens at its top, forwards and backwards, and the focus stays on the button", async () => {
    const { user } = setup({ platform: "windows", meetingApps: [] });
    await screen.findByText("Step 1 of 3");
    // jsdom has no layout: scrollTop only keeps the value it is given.
    const page = document.documentElement;
    const clickScrolledDown = async (name: string) => {
      page.scrollTop = 300;
      await user.click(screen.getByRole("button", { name }));
    };

    await clickScrolledDown("Next");
    expect(screen.getByText("Step 2 of 3")).toBeInTheDocument();
    expect(page.scrollTop).toBe(0);
    expect(screen.getByRole("button", { name: "Next" })).toHaveFocus();

    // A change within a step does not move the page.
    page.scrollTop = 300;
    await user.type(screen.getByRole("combobox", { name: "Languages spoken in your meetings" }), "catal{Enter}");
    expect(screen.getByText("Model: Whisper Large v3 Turbo")).toBeInTheDocument();
    expect(page.scrollTop).toBe(300);

    await clickScrolledDown("Next");
    await clickScrolledDown("Next");
    expect(screen.getByRole("heading", { level: 2, name: "What else Nokoe does" })).toBeInTheDocument();
    expect(page.scrollTop).toBe(0);
    expect(screen.getByRole("button", { name: "Start using Nokoe" })).toHaveFocus();

    await clickScrolledDown("Back");
    expect(screen.getByText("Step 3 of 3")).toBeInTheDocument();
    expect(page.scrollTop).toBe(0);
    expect(screen.getByRole("button", { name: "Back" })).toHaveFocus();
  });

  it.each([
    ["a click", (user: UserEvent) => user.click(screen.getByRole("button", { name: "Start using Nokoe" }))],
    ["the keyboard", (user: UserEvent) => user.keyboard("{Enter}")],
  ])("a double click on the last step's Next stops at the last page, and %s then finishes", async (_, start) => {
    const { user, saved, onDone } = setup({ platform: "windows", meetingApps: [] });
    await screen.findByText("Step 1 of 3");
    await user.click(screen.getByRole("button", { name: "Next" }));
    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Step 3 of 3")).toBeInTheDocument();

    await user.dblClick(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByRole("heading", { level: 2, name: "What else Nokoe does" })).toBeInTheDocument();
    expect(core.callsTo("save_settings")).toEqual([]);
    expect(onDone).not.toHaveBeenCalled();

    // The focus is still on the button, which now says Start using Nokoe.
    expect(screen.getByRole("button", { name: "Start using Nokoe" })).toHaveFocus();
    await start(user);
    await waitFor(() => expect(onDone).toHaveBeenCalledTimes(1));
    expect(saved().setupDone).toBe(true);
  });

  it("Enter held on Next stops at the last page, and pressing it again finishes", async () => {
    const { user, saved, onDone } = setup({ platform: "windows", meetingApps: [] });
    await screen.findByText("Step 1 of 3");
    screen.getByRole("button", { name: "Next" }).focus();

    await user.keyboard("{Enter>8/}");
    expect(screen.getByRole("heading", { level: 2, name: "What else Nokoe does" })).toBeInTheDocument();
    expect(core.callsTo("save_settings")).toEqual([]);
    expect(onDone).not.toHaveBeenCalled();
    // Another held key does what it always does, such as scrolling the page.
    expect(fireEvent.keyDown(screen.getByRole("button", { name: "Start using Nokoe" }), { key: "ArrowDown", repeat: true })).toBe(true);

    await user.keyboard("{Enter}");
    await waitFor(() => expect(onDone).toHaveBeenCalledTimes(1));
    expect(saved().setupDone).toBe(true);
  });

  it("Skip setup on step 1 saves setupDone and changes nothing else", async () => {
    const { user, saved, onDone } = setup();

    await screen.findByText("Step 1 of 5");
    await user.click(screen.getByRole("button", { name: "Skip setup" }));

    await waitFor(() => expect(onDone).toHaveBeenCalled());
    expect(saved().setupDone).toBe(true);
    expect(saved().appLanguage).toBe("");
  });

  it("choosing Español in step 1 switches to Spanish right away and saves it", async () => {
    const { user, saved } = setup();

    const select = await screen.findByRole("combobox", { name: "App language" });
    await user.selectOptions(select, "es");

    expect(await screen.findByText("Paso 1 de 5")).toBeInTheDocument();
    await waitFor(() => expect(saved().appLanguage).toBe("es"));
  });

  it("adding Català recommends Whisper Large v3 Turbo, saves before downloading, and shows progress", async () => {
    const { user, saved, models } = setup();
    let resolveDownload!: () => void;
    let savedBeforeDownload: Settings | null = null;
    core.on("download_speech_model", () => {
      savedBeforeDownload = { ...saved() };
      return new Promise<void>((resolve) => {
        resolveDownload = () => {
          models.find((m) => m.id === "whisper-large-v3-turbo")!.downloaded = true;
          resolve();
        };
      });
    });

    await screen.findByText("Step 1 of 5");
    await user.click(screen.getByRole("button", { name: "Next" }));
    await user.type(screen.getByRole("combobox", { name: "Languages spoken in your meetings" }), "catal{Enter}");

    expect(screen.getByText("Model: Whisper Large v3 Turbo")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Download (about 574 MB)" }));

    await waitFor(() =>
      expect(core.callsTo("download_speech_model")).toEqual([{ id: "whisper-large-v3-turbo" }]),
    );
    expect(savedBeforeDownload!.speechModel).toBe("whisper-large-v3-turbo");
    expect(savedBeforeDownload!.languages).toEqual(["es", "en", "ca"]);

    core.emit(EVENTS.modelDownload, {
      file: "whisper",
      downloadedBytes: 287_020_597,
      totalBytes: 574_041_195,
    });
    expect(await screen.findByText("Downloading… 50%")).toBeInTheDocument();

    resolveDownload();
    expect(await screen.findByText("Downloaded and ready.")).toBeInTheDocument();
  });

  it("adding Nederlands keeps Parakeet v3, which knows it", async () => {
    const { user } = setup();

    await screen.findByText("Step 1 of 5");
    await user.click(screen.getByRole("button", { name: "Next" }));
    await user.type(screen.getByRole("combobox", { name: "Languages spoken in your meetings" }), "neder{Enter}");

    expect(screen.getByRole("button", { name: /Nederlands/ })).toBeInTheDocument();
    expect(screen.getByText("Model: Parakeet v3")).toBeInTheDocument();
  });

  it("with Español and English, the download calls download_models, not download_speech_model", async () => {
    const { user } = setup();
    core.on("download_models", null);

    await screen.findByText("Step 1 of 5");
    await user.click(screen.getByRole("button", { name: "Next" }));
    await user.click(screen.getByRole("button", { name: /Download \(about/ }));

    await waitFor(() => expect(core.callsTo("download_models")).toHaveLength(1));
    expect(core.callsTo("download_speech_model")).toEqual([]);
  });

  it("sound test reports mic heard and system silent, and opens system audio settings", async () => {
    const { user } = setup();
    core
      .on("test_audio", {
        mic: { opened: true, heard: true, error: null },
        system: { opened: true, heard: false, error: null },
      })
      .on("open_privacy_settings", null);

    await screen.findByText("Step 1 of 5");
    await user.click(screen.getByRole("button", { name: "Next" }));
    await user.click(screen.getByRole("button", { name: "Next" }));

    await user.click(screen.getByRole("button", { name: "Test the sound" }));

    expect(await screen.findByText(/The microphone works\./)).toBeInTheDocument();
    expect(screen.getByText(/Nothing was heard from the system audio/)).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Open the system audio settings" }));
    expect(core.callsTo("open_privacy_settings")).toEqual([{ pane: "systemAudio" }]);
  });

  it("AI notes switches between service, local and none without changing autoNotes or liveNotes", async () => {
    const { user, saved } = setup({
      overrides: { autoNotes: true, liveNotes: true },
    });

    await screen.findByText("Step 1 of 5");
    await user.click(screen.getByRole("button", { name: "Next" }));
    await user.click(screen.getByRole("button", { name: "Next" }));
    await user.click(screen.getByRole("button", { name: "Next" }));

    await user.click(screen.getByRole("radio", { name: /An AI service/ }));
    expect(screen.getByText(/receives the text of each transcript/)).toBeInTheDocument();
    expect(await screen.findByRole("radio", { name: /Claude Code/ })).toBeInTheDocument();
    expect(screen.queryByRole("radio", { name: /Local model/ })).not.toBeInTheDocument();
    await waitFor(() => {
      expect(saved().notesEnabled).toBe(true);
      expect(saved().notesProvider).toBe("claude-cli");
    });

    await user.click(screen.getByRole("radio", { name: /A model on this computer/ }));
    await waitFor(() => {
      expect(saved().notesEnabled).toBe(true);
      expect(saved().notesProvider).toBe("local");
    });

    await user.click(screen.getByRole("radio", { name: /No AI notes/ }));
    await waitFor(() => expect(saved().notesEnabled).toBe(false));

    expect(saved().autoNotes).toBe(true);
    expect(saved().liveNotes).toBe(true);
  });
});
