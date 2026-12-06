import { describe, expect, it } from "vitest";
import type { SpeechModelInfo } from "../../types";
import { recommendedModel, setupSteps } from "./steps";

const MODELS: SpeechModelInfo[] = [
  {
    id: "parakeet-v3",
    name: "Parakeet v3",
    description: "Fastest in 25 European languages",
    engine: "parakeet",
    grades: [],
    languages: ["es", "en", "fr", "de", "it", "pt"],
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

describe("setupSteps", () => {
  it("includes permissions on macOS and detection when meeting apps exist", () => {
    expect(setupSteps("macos", 6)).toEqual(["language", "transcription", "permissions", "notes", "detection"]);
  });

  it("has three steps on Windows and Linux without meeting apps", () => {
    expect(setupSteps("windows", 0)).toEqual(["language", "transcription", "notes"]);
    expect(setupSteps("linux", 0)).toEqual(["language", "transcription", "notes"]);
  });

  it("omits detection on macOS when no meeting apps are listed", () => {
    expect(setupSteps("macos", 0)).toEqual(["language", "transcription", "permissions", "notes"]);
  });
});

describe("recommendedModel", () => {
  it("picks Parakeet for Spanish and English", () => {
    const res = recommendedModel(MODELS, ["es", "en"]);
    expect(res.model.id).toBe("parakeet-v3");
    expect(res.covers).toBe(true);
  });

  it("picks Whisper Large v3 Turbo when Catalan is included", () => {
    const res = recommendedModel(MODELS, ["es", "ca"]);
    expect(res.model.id).toBe("whisper-large-v3-turbo");
    expect(res.covers).toBe(true);
  });

  it("falls back to Parakeet with covers: false when Whisper is unavailable", () => {
    const unavailable = MODELS.map((m) => (m.engine === "whisper" ? { ...m, available: false } : m));
    const res = recommendedModel(unavailable, ["ca"]);
    expect(res.model.id).toBe("parakeet-v3");
    expect(res.covers).toBe(false);
  });

  it("picks Parakeet when no languages are selected", () => {
    const res = recommendedModel(MODELS, []);
    expect(res.model.id).toBe("parakeet-v3");
    expect(res.covers).toBe(true);
  });
});
