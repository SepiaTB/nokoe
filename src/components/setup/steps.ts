import type { SpeechModelInfo } from "../../types";

export type StepId = "language" | "transcription" | "permissions" | "notes" | "detection";

/** The steps that apply here: the permissions only on macOS, detection only where the core lists meeting apps. */
export function setupSteps(platform: string, meetingApps: number): StepId[] {
  return [
    "language",
    "transcription",
    ...(platform === "macos" ? (["permissions"] as const) : []),
    "notes",
    ...(meetingApps > 0 ? (["detection"] as const) : []),
  ];
}

/**
 * The model for these languages: the first available one in catalog order that knows them all
 * (Parakeet first), or Parakeet with `covers: false` when none does here (Whisper on Linux).
 */
export function recommendedModel(
  models: SpeechModelInfo[],
  languages: string[],
): { model: SpeechModelInfo; covers: boolean } {
  const fit = models.find((m) => m.available && languages.every((l) => m.languages.includes(l)));
  return fit
    ? { model: fit, covers: true }
    : { model: models.find((m) => m.id === "parakeet-v3") ?? models[0], covers: false };
}

export type DownloadState = {
  modelId: string;
  fraction: number;
  status: "downloading" | "done" | "error";
  error: string | null;
};
