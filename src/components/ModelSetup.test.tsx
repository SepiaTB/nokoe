import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { EVENTS } from "../api";
import { core } from "../test/core";
import { settings } from "../test/fixtures";
import type { ModelStatus, SpeechModelInfo } from "../types";
import { ModelSetup } from "./ModelSetup";
import { RecordingView } from "./RecordingView";

const MODELS: SpeechModelInfo[] = [
  {
    id: "parakeet-v3",
    name: "Parakeet v3",
    description: "Fastest in 25 European languages",
    engine: "parakeet",
    grades: [],
    languages: ["es", "en"],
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
    languages: ["es", "en", "ca"],
    speed: 3,
    sizeBytes: 574_041_195,
    downloaded: false,
    available: true,
    cpuOnly: false,
    tag: "Recommended",
  },
  {
    // As on Linux, where Whisper does not run.
    id: "whisper-small",
    name: "Whisper Small",
    description: "Light, with many languages",
    engine: "whisper",
    grades: [],
    languages: ["es", "en", "ca"],
    speed: 3,
    sizeBytes: 264_464_607,
    downloaded: false,
    available: false,
    cpuOnly: false,
    tag: null,
  },
];

/** Nothing on disk. Its size (707 MB) is not Parakeet's in the catalog (670 MB), so a test can tell them apart. */
const STATUS: ModelStatus = {
  ready: false,
  diarizationReady: false,
  totalBytes: 707_484_013,
  missingBytes: 707_484_013,
  dir: "/m",
  downloading: false,
};

/** Half of Whisper Large v3 Turbo. */
const HALF = { file: "whisper", downloadedBytes: 287_020_597, totalBytes: 574_041_195 };

function setup({ speechModel = "whisper-large-v3-turbo", downloading = false, catalog = MODELS as unknown } = {}) {
  core
    .on("get_settings", { ...settings, speechModel })
    .on("list_speech_models", catalog)
    .on("download_models", null)
    .on("download_speech_model", null);
  const onDownloaded = vi.fn();
  render(<ModelSetup status={{ ...STATUS, downloading }} onDownloaded={onDownloaded} />);
  return { onDownloaded, user: userEvent.setup() };
}

describe("Model download card", () => {
  it("names the model chosen in Settings and downloads that one", async () => {
    const { onDownloaded, user } = setup();
    expect(await screen.findByText("Whisper Large v3 Turbo")).toBeInTheDocument();
    expect(screen.getByText(/about 574 MB/)).toBeInTheDocument();
    expect(screen.queryByText(/Parakeet/)).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Download model" }));
    await waitFor(() => expect(core.callsTo("download_speech_model")).toEqual([{ id: "whisper-large-v3-turbo" }]));
    expect(core.callsTo("download_models")).toEqual([]);

    // Its own download ends like any other: the core's event tells the view, once.
    core.emit(EVENTS.modelDownloadEnded, { error: null });
    expect(onDownloaded).toHaveBeenCalledTimes(1);
  });

  it("offers Parakeet, with download_models, when Parakeet is the model chosen", async () => {
    const { user } = setup({ speechModel: "parakeet-v3" });
    expect(await screen.findByText("Parakeet v3")).toBeInTheDocument();
    expect(screen.getByText(/about 707 MB/)).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Download model" }));
    await waitFor(() => expect(core.callsTo("download_models")).toHaveLength(1));
    expect(core.callsTo("download_speech_model")).toEqual([]);
  });

  it.each(["whisper-small", "whisper-medium"])(
    "offers Parakeet when the chosen model (%s) does not run here or is not in the catalog",
    async (speechModel) => {
      setup({ speechModel });
      expect(await screen.findByText("Parakeet v3")).toBeInTheDocument();
      expect(screen.queryByText(/Whisper/)).not.toBeInTheDocument();
    },
  );

  it("offers Parakeet when the catalog cannot be read", async () => {
    setup({ catalog: () => Promise.reject("The catalog could not be read") });
    expect(await screen.findByText("Parakeet v3")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Download model" })).toBeInTheDocument();
  });

  it("names no model and offers no download until it knows the one chosen", async () => {
    // The settings never arrive: meanwhile the card must not offer Parakeet, the bug itself.
    core.on("get_settings", () => new Promise(() => undefined)).on("list_speech_models", MODELS);
    render(<ModelSetup status={STATUS} onDownloaded={vi.fn()} />);
    await waitFor(() => expect(core.callsTo("get_settings")).toHaveLength(1));
    expect(screen.getByText("Loading…")).toBeInTheDocument();
    expect(screen.queryByText(/Parakeet/)).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Download model" })).not.toBeInTheDocument();
  });

  it("follows a download it did not start, and tells the view when it finished", async () => {
    const { onDownloaded } = setup({ downloading: true });
    expect(await screen.findByText("Whisper Large v3 Turbo")).toBeInTheDocument();
    expect(screen.getByText("Starting…")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Download model" })).not.toBeInTheDocument();

    core.emit(EVENTS.modelDownload, HALF);
    expect(screen.getByText("287 MB of 574 MB (50%)")).toBeInTheDocument();

    core.emit(EVENTS.modelDownloadEnded, { error: null });
    expect(onDownloaded).toHaveBeenCalledTimes(1);
    expect(core.callsTo("download_speech_model")).toEqual([]);
  });

  it("when a download it did not start fails, says why and offers it again", async () => {
    const { onDownloaded, user } = setup({ downloading: true });
    await screen.findByText("Whisper Large v3 Turbo");
    core.emit(EVENTS.modelDownload, HALF);
    core.emit(EVENTS.modelDownloadEnded, { error: "The download of whisper was cut off" });

    expect(screen.getByText("The download of whisper was cut off")).toBeInTheDocument();
    expect(onDownloaded).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Download model" }));
    await waitFor(() => expect(core.callsTo("download_speech_model")).toEqual([{ id: "whisper-large-v3-turbo" }]));
    expect(screen.queryByText("The download of whisper was cut off")).not.toBeInTheDocument();
    // The new download starts from nothing, not from the failed one's last progress.
    expect(screen.getByText("Starting…")).toBeInTheDocument();
  });

  it("a refused download says why, and the download already running brings the bar back", async () => {
    const { user } = setup();
    core.on("download_speech_model", () => Promise.reject("A download is already in progress"));
    await user.click(await screen.findByRole("button", { name: "Download model" }));

    expect(await screen.findByText("A download is already in progress")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Download model" })).toBeInTheDocument();
    core.emit(EVENTS.modelDownload, HALF);
    expect(screen.getByText("287 MB of 574 MB (50%)")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Download model" })).not.toBeInTheDocument();
  });
});

describe("The Recording view after the setup", () => {
  it("shows the setup's Whisper download, not Parakeet, and the controls once it finished", async () => {
    core
      .on("get_model_status", { ...STATUS, downloading: true })
      .on("get_engine_status", { state: "not-loaded", engineName: null, error: null })
      .on("get_recording_status", { state: "idle", session: null })
      .on("get_settings", { ...settings, speechModel: "whisper-large-v3-turbo" })
      .on("list_speech_models", MODELS);
    render(<RecordingView info={null} onOpenMeeting={vi.fn()} onOpenNote={vi.fn()} />);

    expect(await screen.findByText("Whisper Large v3 Turbo")).toBeInTheDocument();
    expect(screen.queryByText(/Parakeet/)).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Download model" })).not.toBeInTheDocument();
    core.emit(EVENTS.modelDownload, HALF);
    expect(screen.getByText("287 MB of 574 MB (50%)")).toBeInTheDocument();

    // The file is on disk when the core announces the end. The event's name is written out,
    // as the core sends it (`events::MODEL_DOWNLOAD_ENDED`, pinned by a Rust test too).
    core.on("get_model_status", { ...STATUS, ready: true, missingBytes: 0 });
    core.emit("model-download-ended", { error: null });
    expect(await screen.findByRole("button", { name: "Start recording" })).toBeInTheDocument();
  });
});
