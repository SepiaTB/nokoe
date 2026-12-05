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

    const mine = await screen.findByRole("region", { name: "En este Mac" });
    expect(within(mine).getByText("Parakeet v3")).toBeInTheDocument();
    expect(within(mine).getByText("En uso")).toBeInTheDocument();
    // Parakeet doesn't know Catalan, but it is already downloaded; Turbo does know it.
    const forYou = screen.getByRole("region", { name: "Para tus idiomas" });
    expect(within(forYou).getByText("Whisper Large v3 Turbo")).toBeInTheDocument();
    expect(within(forYou).getByText("Recomendado")).toBeInTheDocument();
    expect(screen.queryByRole("region", { name: "Les falta algún idioma" })).not.toBeInTheDocument();
  });

  it("downloads a model showing progress and then lets you use it", async () => {
    let downloaded = false;
    const { user, saved } = setup({}, () => [PARAKEET, { ...TURBO, downloaded }]);
    let finish: () => void = () => undefined;
    core.on("download_speech_model", () => new Promise<void>((resolve) => (finish = resolve)));

    await user.click(await screen.findByRole("button", { name: "Descargar Whisper Large v3 Turbo" }));
    core.emit(EVENTS.modelDownload, { file: "whisper", downloadedBytes: 287_000_000, totalBytes: 574_000_000 });
    expect(screen.getByText("Descargando… 50 %")).toBeInTheDocument();
    downloaded = true;
    finish();

    await user.click(await screen.findByRole("button", { name: "Usar" }));
    await waitFor(() => expect(saved().speechModel).toBe("whisper-large-v3-turbo"));
    expect(core.callsTo("download_speech_model")).toEqual([{ id: "whisper-large-v3-turbo" }]);
  });

  it("with Whisper in use, the transcription language can be set", async () => {
    const { user, saved } = setup({ speechModel: "whisper-large-v3-turbo" }, [PARAKEET, { ...TURBO, downloaded: true }]);

    await user.selectOptions(await screen.findByRole("combobox", { name: "Idioma de la transcripción" }), "ca");

    await waitFor(() => expect(saved().transcriptionLanguage).toBe("ca"));
  });

  it("deleting a downloaded Whisper model asks for confirmation", async () => {
    const { user } = setup({}, [PARAKEET, { ...TURBO, downloaded: true }]);
    core.on("delete_speech_model", null);

    await user.click(await screen.findByRole("button", { name: "Borrar Whisper Large v3 Turbo" }));
    expect(core.callsTo("delete_speech_model")).toHaveLength(0);
    await user.click(screen.getByRole("button", { name: "Sí, borrar Whisper Large v3 Turbo" }));
    expect(core.callsTo("delete_speech_model")).toEqual([{ id: "whisper-large-v3-turbo" }]);
  });

  it("adding a language saves it to the settings", async () => {
    const { user, saved } = setup();

    await user.type(await screen.findByLabelText("Idiomas que usas"), "Català{Enter}");

    await waitFor(() => expect(saved().languages).toEqual(["es", "en", "ca"]));
  });
});
