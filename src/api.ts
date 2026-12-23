/**
 * Access to the core: commands and event names.
 * Each function maps to a `#[tauri::command]` in `src-tauri/src/commands.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  AudioCheck,
  ConnectorInfo,
  DetectionPanel,
  EngineStatus,
  FeedbackInfo,
  McpSetup,
  MeetingAppInfo,
  Microphone,
  MeetingDetail,
  MeetingMeta,
  MeetingSummary,
  ModelStatus,
  ProviderCheck,
  Question,
  QuickNoteOutcome,
  RecordingStatus,
  SecretsStatus,
  SessionInfo,
  Settings,
  SpeechModelInfo,
  StorageInfo,
  TemplateInfo,
} from "./types";

export const api = {
  getAppInfo: () => invoke<AppInfo>("get_app_info"),

  getModelStatus: () => invoke<ModelStatus>("get_model_status"),
  downloadModels: () => invoke<void>("download_models"),
  getEngineStatus: () => invoke<EngineStatus>("get_engine_status"),

  getRecordingStatus: () => invoke<RecordingStatus>("get_recording_status"),
  startRecording: () => invoke<SessionInfo>("start_recording"),
  stopRecording: () => invoke<MeetingMeta>("stop_recording"),
  /** Quick note (D59): starts one, marks the start or end of a fragment of the recording, or stops. */
  toggleQuickNote: () => invoke<QuickNoteOutcome>("toggle_quick_note"),
  cancelQuickNote: () => invoke<void>("cancel_quick_note"),

  listMeetings: (query?: string) =>
    invoke<MeetingSummary[]>("list_meetings", { query: query?.trim() || null }),
  deleteMeeting: (id: string) => invoke<void>("delete_meeting", { id }),
  getMeeting: (id: string) => invoke<MeetingDetail>("get_meeting", { id }),
  renameMeeting: (id: string, title: string) =>
    invoke<MeetingMeta>("rename_meeting", { id, title }),
  setParticipants: (id: string, participants: string[]) =>
    invoke<MeetingMeta>("set_participants", { id, participants }),
  diarizeMeeting: (id: string) => invoke<number | null>("diarize_meeting", { id }),
  setSpeakerName: (id: string, speaker: number, name: string) =>
    invoke<MeetingMeta>("set_speaker_name", { id, speaker, name }),
  acceptSpeakerSuggestions: (id: string) => invoke<MeetingMeta>("accept_speaker_suggestions", { id }),
  dismissSpeakerSuggestion: (id: string, speaker: number) =>
    invoke<MeetingMeta>("dismiss_speaker_suggestion", { id, speaker }),
  /** Fixes the transcript with a correction the AI suggested and adds it to Settings → Corrections (#4). */
  applyCorrectionSuggestion: (id: string, wrong: string) =>
    invoke<MeetingMeta>("apply_correction_suggestion", { id, wrong }),
  dismissCorrectionSuggestion: (id: string, wrong: string) =>
    invoke<MeetingMeta>("dismiss_correction_suggestion", { id, wrong }),
  /** `lang`: the language of the built-in structures (the window's, if the core does not have it yet). */
  listTemplates: (lang?: string) => invoke<TemplateInfo[]>("list_templates", { lang }),
  getStorage: (days: number) => invoke<StorageInfo>("get_storage", { days }),
  /** Opens the save dialog in the core and returns the path written, or null if cancelled. */
  exportMeeting: (id: string) => invoke<string | null>("export_meeting", { id }),
  /** The same for subtitles: `.srt` or `.vtt`, by the extension chosen in the dialog. */
  exportSubtitles: (id: string) => invoke<string | null>("export_subtitles", { id }),
  deleteMeetingAudio: (id: string) => invoke<number>("delete_meeting_audio", { id }),
  deleteOldAudio: (days: number) => invoke<number>("delete_old_audio", { days }),
  getQuestions: (id: string) => invoke<Question[]>("get_questions", { id }),
  askMeeting: (id: string, question: string) => invoke<Question[]>("ask_meeting", { id, question }),
  clearQuestions: (id: string) => invoke<void>("clear_questions", { id }),
  setMeetingTemplate: (id: string, template: string | null) =>
    invoke<MeetingMeta>("set_meeting_template", { id, template }),
  generateNotes: (id: string) => invoke<string>("generate_notes", { id }),
  openMeetingFolder: (id: string) => invoke<void>("open_meeting_folder", { id }),
  openMeetingsFolder: () => invoke<void>("open_meetings_folder"),
  openLogsFolder: () => invoke<void>("open_logs_folder"),
  getFeedbackInfo: () => invoke<FeedbackInfo>("get_feedback_info"),
  importAudio: (path: string) => invoke<string>("import_audio", { path }),
  importExtensions: () => invoke<string[]>("import_extensions"),
  importUrl: (url: string) => invoke<string>("import_url", { url }),
  listSpeechModels: () => invoke<SpeechModelInfo[]>("list_speech_models"),
  downloadSpeechModel: (id: string) => invoke<void>("download_speech_model", { id }),
  deleteSpeechModel: (id: string) => invoke<void>("delete_speech_model", { id }),
  retranscribeMeeting: (id: string, model: string, language: string | null) =>
    invoke<number>("retranscribe_meeting", { id, model, language }),

  /** Meeting detection (D64): the apps it can watch (none outside macOS and Windows), the panel and its buttons. */
  listMeetingApps: () => invoke<MeetingAppInfo[]>("list_meeting_apps"),
  getDetectionPanel: () => invoke<DetectionPanel>("get_detection_panel"),
  detectionAction: (action: "record" | "dismiss" | "keep") => invoke<void>("detection_action", { action }),

  /** The input devices, with the system's default marked. */
  listMicrophones: () => invoke<Microphone[]>("list_microphones"),

  /** First-run setup (D84): opens the mic and the system audio for a few seconds (macOS asks for
   * the permissions), with their levels as `audio-level` events, and says what each one heard. */
  testAudio: () => invoke<AudioCheck>("test_audio"),
  openPrivacySettings: (pane: "microphone" | "systemAudio") => invoke<void>("open_privacy_settings", { pane }),

  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<Settings>("save_settings", { settings }),
  getSecretsStatus: () => invoke<SecretsStatus>("get_secrets_status"),
  setSecret: (account: string, value: string) =>
    invoke<SecretsStatus>("set_secret", { args: { account, value } }),
  listConnectors: () => invoke<ConnectorInfo[]>("list_connectors"),
  checkNotesProvider: (settings: Settings) =>
    invoke<ProviderCheck>("check_notes_provider", { settings }),
  getMcpSetup: () => invoke<McpSetup>("get_mcp_setup"),
};

/** Core event names (`src-tauri/src/events.rs`). */
export const EVENTS = {
  recordingState: "recording-state",
  audioLevel: "audio-level",
  transcriptSegment: "transcript-segment",
  transcriptSegmentRemoved: "transcript-segment-removed",
  liveNotes: "live-notes",
  notesStatus: "notes-status",
  modelDownload: "model-download",
  modelDownloadEnded: "model-download-ended",
  engineStatus: "engine-status",
  appWarning: "app-warning",
  meetingsChanged: "meetings-changed",
  navigate: "navigate",
  importProgress: "import-progress",
  retranscribeProgress: "retranscribe-progress",
  quickNoteSaved: "quick-note-saved",
  detectionPanel: "detection-panel",
} as const;
