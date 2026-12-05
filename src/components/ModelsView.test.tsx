import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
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

  it("adding a language saves it to the settings", async () => {
    const { user, saved } = setup();

    await user.type(await screen.findByLabelText("Languages you use"), "Català{Enter}");

    await waitFor(() => expect(saved().languages).toEqual(["es", "en", "ca"]));
  });
});
