import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { CONNECTORS } from "../../dev/connectors";
import { core } from "../../test/core";
import { mcpSetup, settings as defaults, templates } from "../../test/fixtures";
import type { MeetingAppInfo, ProviderCheck, Settings } from "../../types";
import { SettingsView } from "./SettingsView";

const CLAUDE_OK: ProviderCheck = { status: "ok", message: "Claude Code 2.1 instalado.", models: [] };

/** Mounts the view with a core that saves in memory. Returns the last saved settings. */
function setup(
  overrides: Partial<Settings> = {},
  check: ProviderCheck | ((s: Settings) => ProviderCheck) = CLAUDE_OK,
  meetingApps: MeetingAppInfo[] = [],
) {
  let saved: Settings = { ...defaults, ...overrides };
  core
    .on("get_settings", () => saved)
    .on("get_secrets_status", { "anthropic-api-key": false, "openai-api-key": false })
    .on("list_connectors", CONNECTORS)
    .on("list_templates", templates)
    .on("plugin:autostart|is_enabled", false)
    .on("list_meeting_apps", meetingApps)
    .on("list_microphones", [
      { name: "MacBook Pro Microphone", isDefault: true },
      { name: "AirPods Pro", isDefault: false },
    ])
    .on("get_mcp_setup", mcpSetup)
    .on("save_settings", ({ settings }) => (saved = settings as Settings))
    .on("check_notes_provider", ({ settings }) =>
      typeof check === "function" ? check(settings as Settings) : check,
    );
  const view = render(<SettingsView />);
  return { ...view, saved: () => saved, user: userEvent.setup() };
}

// The check waits 600 ms after the last change.
const AFTER_CHECK = { timeout: 2_000 };

describe("General settings", () => {
  it("changing the app language switches the window right away and saves it", async () => {
    core.on("get_app_info", { systemLanguage: "en" });
    const { user, saved } = setup();
    const select = await screen.findByRole("combobox", { name: "App language" });
    expect(await screen.findByRole("option", { name: "System (English)" })).toBeInTheDocument();

    await user.selectOptions(select, "es");

    expect(await screen.findByRole("combobox", { name: "Idioma de la app" })).toHaveValue("es");
    expect(screen.getByRole("switch", { name: "Generar notas con IA" })).toBeInTheDocument();
    await waitFor(() => expect(saved().appLanguage).toBe("es"));

    // Back to the system's language.
    await user.selectOptions(screen.getByRole("combobox", { name: "Idioma de la app" }), "");
    expect(await screen.findByRole("combobox", { name: "App language" })).toHaveValue("");
    await waitFor(() => expect(saved().appLanguage).toBe(""));
  });
});

describe("Microphone", () => {
  it("records the system's default unless another one is chosen", async () => {
    const { user, saved } = setup();
    const select = await screen.findByRole("combobox", { name: "Microphone" });
    expect(await screen.findByRole("option", { name: "System default (MacBook Pro Microphone)" })).toBeInTheDocument();
    expect(select).toHaveValue("");

    await user.selectOptions(select, "AirPods Pro");
    await waitFor(() => expect(saved().microphone).toBe("AirPods Pro"));
  });

  it("keeps a chosen microphone that is not connected now, and says so", async () => {
    setup({ microphone: "Jabra Evolve" });
    expect(await screen.findByRole("combobox", { name: "Microphone" })).toHaveValue("Jabra Evolve");
    expect(screen.getByRole("option", { name: "Jabra Evolve (not connected)" })).toBeInTheDocument();
  });
});

describe("Corrections", () => {
  it("saves one rule per line", async () => {
    const { user, saved } = setup();
    const box = await screen.findByRole("textbox", { name: "Corrections" });
    await user.type(box, "Ikker = Iker{enter}parakit = Parakeet");
    await waitFor(() => expect(saved().corrections).toBe("Ikker = Iker\nparakit = Parakeet"));
  });
});

describe("Meeting detection settings", () => {
  const APPS = [
    { id: "teams", name: "Microsoft Teams" },
    { id: "zoom", name: "Zoom" },
    { id: "browsers", name: "Browsers" },
  ];

  it("is not shown where the core lists no meeting apps", async () => {
    setup();
    await screen.findByRole("switch", { name: "Generate notes with AI" });
    expect(screen.queryByRole("switch", { name: "Offer to record meetings" })).not.toBeInTheDocument();
  });

  it("is off by default; turning it on shows the apps, with Teams ticked", async () => {
    const { user, saved } = setup({}, CLAUDE_OK, APPS);
    const toggle = await screen.findByRole("switch", { name: "Offer to record meetings" });
    expect(toggle).toHaveAttribute("aria-checked", "false");
    expect(screen.queryByRole("checkbox")).not.toBeInTheDocument();

    await user.click(toggle);

    expect(screen.getByRole("checkbox", { name: "Microsoft Teams" })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: "Browsers (any website that uses the microphone)" })).not.toBeChecked();
    await waitFor(() => expect(saved().meetingDetection).toBe(true));
  });

  it("ticking and unticking apps saves them in the catalog's order", async () => {
    const { user, saved } = setup({ meetingDetection: true }, CLAUDE_OK, APPS);
    await user.click(await screen.findByRole("checkbox", { name: "Browsers (any website that uses the microphone)" }));
    await user.click(screen.getByRole("checkbox", { name: "Zoom" }));
    await waitFor(() => expect(saved().detectionApps).toEqual(["teams", "zoom", "browsers"]));

    await user.click(screen.getByRole("checkbox", { name: "Microsoft Teams" }));
    await user.click(screen.getByRole("checkbox", { name: "Zoom" }));
    await user.click(screen.getByRole("checkbox", { name: "Browsers (any website that uses the microphone)" }));
    expect(screen.getByText("Tick at least one app.")).toBeInTheDocument();
    await waitFor(() => expect(saved().detectionApps).toEqual([]));
  });
});

describe("Notes settings", () => {
  it("with notes off it shows no providers; turning them on shows them and saves automatically", async () => {
    const { user, saved } = setup();
    const toggle = await screen.findByRole("switch", { name: "Generate notes with AI" });
    expect(screen.queryByRole("radiogroup")).not.toBeInTheDocument();

    await user.click(toggle);

    expect(screen.getByRole("radio", { name: /Claude Code/ })).toHaveAttribute("aria-checked", "true");
    await waitFor(() => expect(saved().notesEnabled).toBe(true));
    expect(await screen.findByText("Saved")).toBeInTheDocument();
    expect(await screen.findByText("Claude Code 2.1 instalado.", {}, AFTER_CHECK)).toBeInTheDocument();
  });

  it("choosing another service suggests Gemini and warns when the API key is missing", async () => {
    const { user } = setup({ notesEnabled: true }, (s) =>
      s.notesProvider === "openai-compatible"
        ? { status: "error", message: "Falta la API key del servicio.", models: [] }
        : CLAUDE_OK,
    );

    await user.click(await screen.findByRole("radio", { name: /Another service/ }));

    expect(await screen.findByRole("textbox", { name: "Server URL" })).toHaveValue(
      "https://generativelanguage.googleapis.com/v1beta/openai",
    );
    expect(screen.getByRole("button", { name: "Gemini" })).toHaveAttribute("aria-pressed", "true");
    expect(await screen.findByText("Falta la API key del servicio.", {}, AFTER_CHECK)).toBeInTheDocument();
  });

  it("offers the models returned by the check and saves the chosen one", async () => {
    const { user, saved } = setup(
      { notesEnabled: true, notesProvider: "local" },
      { status: "warning", message: "Conectado. Elige un modelo.", models: ["llama3.1:8b", "qwen3:14b"] },
    );

    const model = await screen.findByRole("combobox", { name: "Model" }, AFTER_CHECK);
    await user.selectOptions(model, "qwen3:14b");

    await waitFor(() => expect(saved().connectors.local?.model).toBe("qwen3:14b"));
  });

  it("switching local server clears the model, which belongs to the other server", async () => {
    const { user, saved } = setup({
      notesEnabled: true,
      notesProvider: "local",
      connectors: { local: { baseUrl: "", model: "llama3.1:8b", reasoning: "" } },
    });

    await user.click(await screen.findByRole("button", { name: "LM Studio" }));

    await waitFor(() => expect(saved().connectors.local?.baseUrl).toBe("http://localhost:1234/v1"));
    expect(saved().connectors.local?.model).toBe("");
  });

  it("builds the list from the connectors the core describes, grouped by kind", async () => {
    setup({ notesEnabled: true });

    const group = await screen.findByRole("radiogroup", { name: "AI provider" });
    const names = (await within(group).findAllByRole("radio"))
      .map((r) => r.querySelector("strong")?.textContent);
    expect(names).toEqual([
      "Claude Code",
      "Codex CLI",
      "Antigravity CLI",
      "Claude API",
      "Local model",
      "Another service",
    ]);
    expect(within(group).getByText("Command line")).toBeInTheDocument();
    expect(within(group).getByText("API and servers")).toBeInTheDocument();
  });

  it("automatic notes are off by default, say what is sent, and can be turned on", async () => {
    const { user, saved } = setup({ notesEnabled: true });
    const toggle = await screen.findByRole("switch", {
      name: "Generate the notes automatically when a recording ends",
    });
    expect(toggle).toHaveAttribute("aria-checked", "false");
    expect(screen.getByText(/The transcript text goes to this service/)).toBeInTheDocument();

    await user.click(toggle);
    await waitFor(() => expect(saved().autoNotes).toBe(true));
  });

  it("Claude Code starts with Sonnet and low reasoning, and saves another level", async () => {
    const { user, saved } = setup({ notesEnabled: true });

    const panel = await screen.findByRole("group", { name: "Claude Code settings" });
    expect(within(panel).getByRole("combobox", { name: "Model" })).toHaveValue("sonnet");
    expect(within(panel).getByRole("button", { name: "Low" })).toHaveAttribute("aria-pressed", "true");

    await user.click(within(panel).getByRole("button", { name: "High" }));

    await waitFor(() => expect(saved().connectors["claude-cli"]?.reasoning).toBe("high"));
    expect(within(panel).getByRole("button", { name: "High" })).toHaveAttribute("aria-pressed", "true");
    // Nothing is saved for the model: it keeps the default.
    expect(saved().connectors["claude-cli"]?.model).toBe("");
  });

  it("a CLI that cannot list its models takes the name typed, and shows only its own levels", async () => {
    const { user, saved } = setup({ notesEnabled: true, notesProvider: "codex-cli" });

    const panel = await screen.findByRole("group", { name: "Codex CLI settings" });
    // Codex has no list of models: a text field, empty by default (Codex's own model).
    await user.type(within(panel).getByRole("textbox", { name: "Model" }), "gpt-5.5");

    await waitFor(() => expect(saved().connectors["codex-cli"]?.model).toBe("gpt-5.5"));
    expect(within(panel).queryByRole("button", { name: "Max" })).not.toBeInTheDocument();
    expect(within(panel).getByRole("button", { name: "Extra high" })).toBeInTheDocument();
  });

  it("the Antigravity models come from the check and the default one can be chosen again", async () => {
    const { user, saved } = setup(
      { notesEnabled: true, notesProvider: "agy-cli" },
      { status: "ok", message: "Antigravity CLI 1.5 installed.", models: ["claude-sonnet-5-5", "gemini-4-carbon"] },
    );

    const model = await screen.findByRole("combobox", { name: "Model" }, AFTER_CHECK);
    expect(model).toHaveValue("");
    expect(within(model).getByRole("option", { name: "Default model" })).toBeInTheDocument();
    await user.selectOptions(model, "gemini-4-carbon");
    await waitFor(() => expect(saved().connectors["agy-cli"]?.model).toBe("gemini-4-carbon"));

    await user.selectOptions(model, "Default model");
    await waitFor(() => expect(saved().connectors["agy-cli"]?.model).toBe(""));
  });

  it("shows what is missing when a program is not installed", async () => {
    setup({ notesEnabled: true, notesProvider: "codex-cli" }, (s) => ({
      status: "error",
      message: `${s.notesProvider} can't be found. Install it with npm.`,
      models: [],
    }));

    expect(await screen.findByText("codex-cli can't be found. Install it with npm.", {}, AFTER_CHECK)).toBeInTheDocument();
  });

  it("testing the connection checks again with the settings being edited", async () => {
    const { user } = setup({ notesEnabled: true });
    await screen.findByText("Claude Code 2.1 instalado.", {}, AFTER_CHECK);

    await user.click(screen.getByRole("button", { name: "Test connection" }));

    await waitFor(() => expect(core.callsTo("check_notes_provider")).toHaveLength(2));
    expect(core.callsTo("check_notes_provider")[1]).toMatchObject({ settings: { notesProvider: "claude-cli" } });
  });

  it("each API connector has its own key, saved in the Keychain under its account", async () => {
    const { user } = setup({ notesEnabled: true, notesProvider: "anthropic" });
    core.on("set_secret", () => ({ "anthropic-api-key": true, "openai-api-key": false }));

    const panel = await screen.findByRole("group", { name: "Claude API settings" });
    await user.type(within(panel).getByLabelText("API key"), "sk-test{Enter}");

    await waitFor(() =>
      expect(core.callsTo("set_secret")).toEqual([{ args: { account: "anthropic-api-key", value: "sk-test" } }]),
    );
    expect(await within(panel).findByPlaceholderText("Saved in the Keychain")).toBeInTheDocument();
  });

  it("edits the vocabulary as tags", async () => {
    const { user, saved } = setup({ notesEnabled: true, vocabulary: "Parakeet" });
    const input = await screen.findByLabelText("Vocabulary");

    await user.type(input, "Tauri{Enter}Ana López,");
    await waitFor(() => expect(saved().vocabulary).toBe("Parakeet, Tauri, Ana López"));

    await user.click(screen.getByRole("button", { name: "Remove “Parakeet”" }));
    await waitFor(() => expect(saved().vocabulary).toBe("Tauri, Ana López"));
  });

  it("saves the default template", async () => {
    const { user, saved } = setup({ notesEnabled: true });

    await user.selectOptions(await screen.findByRole("combobox", { name: /Default template/ }), "daily");

    await waitFor(() => expect(saved().defaultTemplate).toBe("daily"));
  });

  it("creates a custom template from a built-in one, edits it and deletes it", async () => {
    const { user, saved } = setup({ notesEnabled: true });

    await user.selectOptions(await screen.findByRole("combobox", { name: "Starting template" }), "daily");
    await user.click(screen.getByRole("button", { name: "Create" }));
    // The structure comes in the app language, and that is what "New from" copies.
    expect(core.callsTo("list_templates")[0]).toEqual({ lang: "en" });
    expect(screen.getByLabelText("Template structure")).toHaveValue("# <Daily>\n\n## Per person");
    const name = screen.getByLabelText("Template name");
    await user.clear(name);
    await user.type(name, "Retro");
    await user.click(screen.getByRole("button", { name: "Save template" }));

    await waitFor(() => expect(saved().customTemplates).toHaveLength(1));
    const [retro] = saved().customTemplates;
    expect(retro).toMatchObject({ name: "Retro", description: "Per person: what they did, what's next and blockers", structure: "# <Daily>\n\n## Per person" });
    expect(retro.id).toMatch(/^propia-/);
    // It can now be chosen as the default template.
    await user.selectOptions(screen.getByRole("combobox", { name: /Default template/ }), retro.id);
    await waitFor(() => expect(saved().defaultTemplate).toBe(retro.id));

    // Deleting it resets the default template to "automatica" (Automatic).
    await user.click(screen.getByRole("button", { name: "Delete “Retro”" }));
    await waitFor(() => expect(saved().customTemplates).toEqual([]));
    expect(saved().defaultTemplate).toBe("automatica");
  });

  it("does not allow saving a custom template without a name", async () => {
    const { user } = setup({ notesEnabled: true });

    await user.click(await screen.findByRole("button", { name: "Create" }));
    await user.clear(screen.getByLabelText("Template name"));

    expect(screen.getByRole("button", { name: "Save template" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByLabelText("Template name")).not.toBeInTheDocument();
  });

  it("chooses and removes the folder meetings are exported to", async () => {
    const { user, saved } = setup({ notesEnabled: true });
    core.on("plugin:dialog|open", "/Users/ana/Obsidian/Reuniones");

    await user.click(await screen.findByRole("button", { name: "Choose folder…" }));
    expect(core.callsTo("plugin:dialog|open")[0]).toMatchObject({ options: { directory: true } });
    await waitFor(() => expect(saved().exportFolder).toBe("/Users/ana/Obsidian/Reuniones"));
    expect(screen.getByText("/Users/ana/Obsidian/Reuniones")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Remove" }));
    await waitFor(() => expect(saved().exportFolder).toBe(""));
    expect(screen.getByText("No folder: export by hand only")).toBeInTheDocument();
  });

  it("the open-at-login switch turns autostart on and off", async () => {
    const { user } = setup();
    let enabled = false;
    core
      .on("plugin:autostart|is_enabled", () => enabled)
      .on("plugin:autostart|enable", () => {
        enabled = true;
      })
      .on("plugin:autostart|disable", () => {
        enabled = false;
      });

    const toggle = await screen.findByRole("switch", { name: "Open at login" });
    await user.click(toggle);
    await waitFor(() => expect(toggle).toHaveAttribute("aria-checked", "true"));
    expect(core.callsTo("plugin:autostart|enable")).toHaveLength(1);
    await user.click(toggle);
    await waitFor(() => expect(toggle).toHaveAttribute("aria-checked", "false"));
  });

  it("saves your name for the notes", async () => {
    const { user, saved } = setup({ notesEnabled: true });

    await user.type(await screen.findByRole("textbox", { name: /Your name/ }), "Laura");

    await waitFor(() => expect(saved().userName).toBe("Laura"));
  });

  it("appends suggestions to the instructions and removes them from the list", async () => {
    const { user, saved } = setup({ notesEnabled: true, notesInstructions: "Sé conciso." });

    await user.click(await screen.findByRole("button", { name: /Highlight risks/ }));

    await waitFor(() =>
      expect(saved().notesInstructions).toBe("Sé conciso.\nHighlight risks and blockers."),
    );
    expect(screen.queryByRole("button", { name: /Highlight risks/ })).not.toBeInTheDocument();
  });

  it("offers to download the voice models when missing and saves the switch", async () => {
    const { user, saved } = setup();
    core.on("get_model_status", { ready: true, diarizationReady: false, totalBytes: 1, missingBytes: 35_276_520, dir: "/m" });
    core.on("download_models", null);

    const download = await screen.findByRole("button", { name: "Download the voice models" });
    expect(screen.getByText(/35 MB/)).toBeInTheDocument();
    await user.click(download);
    expect(core.callsTo("download_models")).toHaveLength(1);

    await user.click(screen.getByRole("switch", { name: "Separate the voices in “Others”" }));
    await waitFor(() => expect(saved().diarizationEnabled).toBe(false));
  });

  it("shows disk usage and frees old audio after confirming", async () => {
    core.on("get_storage", {
      meetings: 4,
      totalBytes: 160_000_000,
      audioBytes: 159_000_000,
      oldAudioBytes: 47_000_000,
      oldAudioMeetings: 1,
      modelsBytes: 707_000_000,
    });
    core
      .on("delete_old_audio", 47_000_000)
      .on("get_settings", defaults)
      .on("get_secrets_status", { "anthropic-api-key": false, "openai-api-key": false });
    core.on("plugin:autostart|is_enabled", false);
    const view = render(<SettingsView />);
    const user = userEvent.setup();

    expect(await view.findByText(/4 transcripts: 160 MB/)).toBeInTheDocument();
    await user.click(view.getByRole("button", { name: "Delete the audio of 1 transcript" }));
    expect(core.callsTo("delete_old_audio")).toHaveLength(0);
    await user.click(view.getByRole("button", { name: /Yes, delete the audio/ }));
    expect(core.callsTo("delete_old_audio")).toEqual([{ days: 30 }]);
    expect(await view.findByText(/Freed 47 MB/)).toBeInTheDocument();
  });

  it("saves pending changes when leaving the tab", async () => {
    const { user, unmount } = setup();
    await user.click(await screen.findByRole("switch", { name: "Generate notes with AI" }));

    unmount();

    expect(core.callsTo("save_settings")).toEqual([{ settings: { ...defaults, notesEnabled: true } }]);
  });

  it("shows the error when the core rejects the settings", async () => {
    const { user } = setup();
    core.on("save_settings", () => {
      throw "El intervalo de notas en vivo debe estar entre 1 y 60 minutos";
    });

    await user.click(await screen.findByRole("switch", { name: "Generate notes with AI" }));

    expect(await screen.findByText(/Could not save: El intervalo/)).toBeInTheDocument();
  });
});

describe("Connect your AI (D85)", () => {
  it("shows the section with the program to give the AI app", async () => {
    setup();
    const section = await screen.findByRole("region", { name: "Connect your AI" });
    expect(within(section).getByText(mcpSetup.command)).toBeInTheDocument();
  });
});
