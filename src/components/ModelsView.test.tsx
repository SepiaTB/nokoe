import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import { settings as defaults } from "../test/fixtures";
import type { Settings, SpeechModelInfo } from "../types";
import { ModelsView } from "./ModelsView";

const model = (overrides: Partial<SpeechModelInfo>): SpeechModelInfo => ({
  id: "x",
  name: "X",
  description: "",
  engine: "whisper",
  grades: [],
  languages: ["es", "en", "ca"],
  speed: 3,
  sizeBytes: 500_000_000,
  downloaded: false,
  available: true,
  cpuOnly: false,
  tag: null,
  ...overrides,
});

const PARAKEET = model({
  id: "parakeet-v3",
  name: "Parakeet v3",
  engine: "parakeet",
  languages: ["es", "en"],
  grades: [
    { language: "es", grade: "A+" },
    { language: "ca", grade: "—" },
  ],
  downloaded: true,
});
const TURBO = model({ id: "whisper-large-v3-turbo", name: "Whisper Large v3 Turbo", tag: "Recomendado" });

function setup(overrides: Partial<Settings> = {}, models: SpeechModelInfo[] | (() => SpeechModelInfo[]) = [PARAKEET, TURBO]) {
  let saved: Settings = { ...defaults, ...overrides };
  core
    .on("list_speech_models", () => (typeof models === "function" ? models() : models))
    .on("get_settings", () => saved)
    .on("save_settings", ({ settings }) => (saved = settings as Settings));
  render(<ModelsView />);
  return { saved: () => saved, user: userEvent.setup() };
}

describe("Models", () => {
  it("separates downloaded models from those that fit your languages and those that don't", async () => {
    setup({ languages: ["es", "ca"] });

    const mine = await screen.findByRole("region", { name: "On this Mac" });
    expect(within(mine).getByText("Parakeet v3")).toBeInTheDocument();
    expect(within(mine).getByText("In use")).toBeInTheDocument();
    // Parakeet doesn't know Catalan, but it is already downloaded; Turbo does know it.
    const forYou = screen.getByRole("region", { name: "For your languages" });
    expect(within(forYou).getByText("Whisper Large v3 Turbo")).toBeInTheDocument();
    expect(within(forYou).getByText("Recommended")).toBeInTheDocument();
    expect(screen.queryByRole("region", { name: "Missing some language" })).not.toBeInTheDocument();
  });

  it("downloads a model showing progress and then lets you use it", async () => {
    let downloaded = false;
    const { user, saved } = setup({}, () => [PARAKEET, { ...TURBO, downloaded }]);
    let finish: () => void = () => undefined;
    core.on("download_speech_model", () => new Promise<void>((resolve) => (finish = resolve)));

    await user.click(await screen.findByRole("button", { name: "Download Whisper Large v3 Turbo" }));
    core.emit(EVENTS.modelDownload, { file: "whisper", downloadedBytes: 287_000_000, totalBytes: 574_000_000 });
    expect(screen.getByText("Downloading… 50%")).toBeInTheDocument();
    downloaded = true;
    finish();

    await user.click(await screen.findByRole("button", { name: "Use" }));
    await waitFor(() => expect(saved().speechModel).toBe("whisper-large-v3-turbo"));
    expect(core.callsTo("download_speech_model")).toEqual([{ id: "whisper-large-v3-turbo" }]);
  });

  it("with Whisper in use, the transcription language can be set", async () => {
    const { user, saved } = setup({ speechModel: "whisper-large-v3-turbo" }, [PARAKEET, { ...TURBO, downloaded: true }]);

    await user.selectOptions(await screen.findByRole("combobox", { name: "Transcription language" }), "ca");

    await waitFor(() => expect(saved().transcriptionLanguage).toBe("ca"));
  });

  it("deleting a downloaded Whisper model asks for confirmation", async () => {
    const { user } = setup({}, [PARAKEET, { ...TURBO, downloaded: true }]);
    core.on("delete_speech_model", null);

    await user.click(await screen.findByRole("button", { name: "Delete Whisper Large v3 Turbo" }));
    expect(core.callsTo("delete_speech_model")).toHaveLength(0);
    await user.click(screen.getByRole("button", { name: "Yes, delete Whisper Large v3 Turbo" }));
    expect(core.callsTo("delete_speech_model")).toEqual([{ id: "whisper-large-v3-turbo" }]);
  });

  it("warns that Whisper runs on the CPU only when the core says so", async () => {
    setup({}, [PARAKEET, { ...TURBO, cpuOnly: true }]);

    expect(await screen.findAllByText("Runs on the CPU here: slow, especially for live recording")).toHaveLength(1);
    // Parakeet (not CPU-only) gets no warning.
    expect(within(screen.getByRole("region", { name: "On this Mac" })).queryByText(/Runs on the CPU/)).not.toBeInTheDocument();
  });

  it("shows no CPU warning where Whisper is not CPU-only (Mac)", async () => {
    setup({}, [PARAKEET, TURBO]);

    await screen.findByText("Whisper Large v3 Turbo");
    expect(screen.queryByText(/Runs on the CPU/)).not.toBeInTheDocument();
  });

  it("says a model is not available on this system instead of offering to download it", async () => {
    setup({}, [PARAKEET, { ...TURBO, available: false }]);

    expect(await screen.findByText("Not available on this system yet")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Download Whisper Large v3 Turbo" })).not.toBeInTheDocument();
  });

  it("adding a language found by a search without accents saves it to the settings", async () => {
    const { user, saved } = setup();

    await user.type(await screen.findByRole("combobox", { name: "Languages you use" }), "catala{Enter}");

    await waitFor(() => expect(saved().languages).toEqual(["es", "en", "ca"]));
  });

  it("offers every language the models know", async () => {
    const { user, saved } = setup({}, [PARAKEET, { ...TURBO, languages: ["es", "en", "ca", "haw"] }]);

    await user.type(await screen.findByRole("combobox", { name: "Languages you use" }), "hawai{Enter}");

    await waitFor(() => expect(saved().languages).toEqual(["es", "en", "haw"]));
  });

  it("lists your languages first in Transcription language, then the others the model knows", async () => {
    setup({ speechModel: "whisper-large-v3-turbo", languages: ["ca", "es"] }, [
      PARAKEET,
      { ...TURBO, languages: ["es", "en", "ca", "de"], downloaded: true },
    ]);

    const select = await screen.findByRole("combobox", { name: "Transcription language" });

    expect(within(select).getAllByRole("option").map((o) => o.getAttribute("value"))).toEqual(["", "ca", "es", "de", "en"]);
    expect(within(select).getByRole("option", { name: "Deutsch (German)" })).toBeInTheDocument();
  });

  it("with no languages saved, counts Español as yours in Transcription language", async () => {
    setup({ speechModel: "whisper-large-v3-turbo", languages: [] }, [
      PARAKEET,
      { ...TURBO, languages: ["es", "en", "ca", "de"], downloaded: true },
    ]);

    const select = await screen.findByRole("combobox", { name: "Transcription language" });

    expect(within(select).getAllByRole("option").map((o) => o.getAttribute("value"))).toEqual(["", "es", "ca", "de", "en"]);
  });

  it("shows Automatic for a saved language the model in use does not know", async () => {
    setup({ speechModel: "whisper-small", transcriptionLanguage: "yue" }, [
      PARAKEET,
      model({ id: "whisper-small", name: "Whisper Small", languages: ["es", "en", "ca"], downloaded: true }),
    ]);

    expect(await screen.findByRole("combobox", { name: "Transcription language" })).toHaveValue("");
  });

  it("removing a language saves the others", async () => {
    const { user, saved } = setup();

    await user.click(await screen.findByRole("button", { name: /English/ }));

    await waitFor(() => expect(saved().languages).toEqual(["es"]));
  });

  it("the grades and the texts wrap, and leave the model's name its room however many languages you use", async () => {
    // jsdom has no layout: this holds the rules that give it, which were measured in Chrome.
    // Vitest leaves imported stylesheets empty, `?raw` ones too, so the file is read from disk.
    const { readFileSync } = await vi.importActual<{ readFileSync(path: string, encoding: "utf8"): string }>("node:fs");
    const sheet = document.createElement("style");
    sheet.textContent = readFileSync("src/App.css", "utf8");
    document.head.append(sheet);
    try {
      const languages = ["es", "en", "ca", "eu", "gl", "fr", "de", "it", "pt"];
      setup({ languages }, [PARAKEET, TURBO, model({ id: "whisper-small", name: "Whisper Small", available: false })]);
      const style = (name: string, part: string) =>
        getComputedStyle(screen.getByText(name).closest(".model-row")!.querySelector(part)!);
      await screen.findByText("Whisper Large v3 Turbo");
      expect(style("Whisper Large v3 Turbo", ".model-info").minWidth).toBe("min-content");
      expect(style("Whisper Large v3 Turbo", ".model-name").minWidth).toBe("165px");
      expect(style("Whisper Large v3 Turbo", ".model-grades").flexWrap).toBe("wrap");
      expect(style("Whisper Large v3 Turbo", ".model-size").flexShrink).toBe("0");
      // The button keeps its width; "Not available on this system yet" does not.
      expect(style("Whisper Large v3 Turbo", ".model-action").flexShrink).toBe("0");
      expect(style("Whisper Small", ".model-action").flexShrink).toBe("1");
      // One line needs the width the window opens with; narrower, the row goes on several.
      const { width } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")).app.windows[0];
      const narrow = [...sheet.sheet!.cssRules].filter(
        (r): r is CSSMediaRule => "media" in r && [...(r as CSSMediaRule).cssRules].some((i) => i.cssText.startsWith(".model-row")),
      );
      expect(narrow.map((r) => r.media.mediaText)).toEqual([`(max-width: ${width - 1}px)`]);
    } finally {
      sheet.remove();
    }
  });

  it("keeps both languages added before the first save comes back", async () => {
    const { user } = setup({}, [PARAKEET, { ...TURBO, languages: ["es", "en", "ca", "gl"] }]);
    const answers: (() => void)[] = [];
    core.on("save_settings", ({ settings }) => new Promise((resolve) => answers.push(() => resolve(settings))));
    const input = await screen.findByRole("combobox", { name: "Languages you use" });

    await user.type(input, "catala{Enter}");
    await user.type(input, "galego{Enter}");
    expect(screen.getByRole("button", { name: /Català/ })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Galego/ })).toBeInTheDocument();
    expect(core.callsTo("save_settings")[1]).toMatchObject({ settings: { languages: ["es", "en", "ca", "gl"] } });

    // The first answer comes back last: it must not take Galego away.
    await act(async () => {
      answers[1]();
      answers[0]();
    });
    expect(screen.getByRole("button", { name: /Galego/ })).toBeInTheDocument();
  });

  it("keeps at least one language: with none saved, Español shows without ×", async () => {
    setup({ languages: [] });

    expect(await screen.findByText("Español")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Español/ })).not.toBeInTheDocument();
  });

  it("a failed save puts the languages back and shows the error", async () => {
    const { user } = setup();
    core.on("save_settings", () => Promise.reject("The disk is full"));

    await user.type(await screen.findByRole("combobox", { name: "Languages you use" }), "catala{Enter}");

    expect(await screen.findByText("The disk is full")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Català/ })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: /English/ })).toBeInTheDocument();
  });

  it("when two quick saves both fail, it shows what was last saved", async () => {
    const { user } = setup({}, [PARAKEET, { ...TURBO, languages: ["es", "en", "ca", "gl"] }]);
    const answers: ((error: string) => void)[] = [];
    core.on("save_settings", () => new Promise((_, reject) => answers.push(reject)));
    const input = await screen.findByRole("combobox", { name: "Languages you use" });

    await user.type(input, "catala{Enter}");
    await user.type(input, "galego{Enter}");
    await act(async () => {
      answers[0]("The disk is full");
      answers[1]("The disk is full");
    });

    // Neither was saved, so Català goes too: the second save built on it.
    expect(screen.getByText("The disk is full")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Català/ })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Galego/ })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: /English/ })).toBeInTheDocument();
  });

  it("after a failed save, it shows the latest save that worked, whatever order the answers came in", async () => {
    const { user } = setup({}, [PARAKEET, { ...TURBO, languages: ["es", "en", "ca", "gl"] }]);
    const answers: { resolve: () => void; reject: (error: string) => void }[] = [];
    core.on(
      "save_settings",
      ({ settings }) => new Promise((resolve, reject) => answers.push({ resolve: () => resolve(settings), reject })),
    );
    const input = await screen.findByRole("combobox", { name: "Languages you use" });

    await user.type(input, "catala{Enter}");
    await user.type(input, "galego{Enter}");
    await user.click(screen.getByRole("button", { name: /English/ }));
    // The second save's answer comes first and the first one's late; the third save fails.
    await act(async () => {
      answers[1].resolve();
      answers[0].resolve();
      answers[2].reject("The disk is full");
    });

    expect(screen.getByRole("button", { name: /English/ })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Galego/ })).toBeInTheDocument();
  });
});
