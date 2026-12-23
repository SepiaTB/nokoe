/**
 * Types shared with the core (Rust). They must match the `struct`s in
 * `src-tauri/src` (serde in camelCase).
 * Full contract: docs/architecture.md
 */

export type Channel = "mic" | "system";

export type Segment = {
  id: string;
  channel: Channel;
  startMs: number;
  endMs: number;
  text: string;
  /** System audio echo picked up by the mic: not shown and not used for the notes. */
  echo: boolean;
  /** Person speaking (system lines once the voices are separated), from 0. */
  speaker?: number | null;
};

export type AppInfo = {
  name: string;
  version: string;
  toggleShortcut: string;
  recordShortcut: string;
  meetingsDir: string;
  /** Logs folder (shown in About). */
  logsDir: string;
  /** App language that matches the system ("es", "en"…), English if none does (D48). */
  systemLanguage: string;
  /** Global shortcut for a quick note (D59). */
  quickNoteShortcut: string;
  /** "macos", "windows" or "linux" (Rust's std::env::consts::OS): which setup steps apply (D84). */
  platform: string;
};

/** What "Report a problem" fills in (About), shown to the user before anything is opened. */
export type FeedbackInfo = {
  /** OS name, version and architecture, e.g. "Mac OS 15.2.0 (aarch64)". */
  system: string;
  /** Transcription model and language, notes connector, voices and detection. */
  setup: string;
  /** The last lines of the log, with the home folder as "~". */
  log: string;
};

export type ModelStatus = {
  ready: boolean;
  /** Whether the (optional) voice separation models are present. */
  diarizationReady: boolean;
  totalBytes: number;
  missingBytes: number;
  dir: string;
  /** A model download is running: the setup's, one from Models or the download card's. */
  downloading: boolean;
};

export type DownloadProgress = {
  file: string;
  downloadedBytes: number;
  totalBytes: number;
};

/** `model-download-ended`: a model download finished (`error` is `null`) or failed. */
export type ModelDownloadEndedEvent = {
  error: string | null;
};

export type EngineStatus = {
  state: "not-loaded" | "loading" | "ready" | "error";
  engineName: string | null;
  error: string | null;
};

export type SourceInfo = {
  channel: Channel;
  sampleRate: number;
  deviceName: string;
};

/** What a stored item is (D59): a recording, imported audio or a quick note. */
export type MeetingKind = "meeting" | "import" | "note";

export type SessionInfo = {
  meetingId: string;
  /** `note` for a quick note recorded on its own; absent or `meeting` otherwise (D59). */
  kind?: MeetingKind;
  title: string;
  startedAt: string;
  sources: SourceInfo[];
  warnings: string[];
};

export type RecordingStatus = {
  state: "idle" | "recording" | "stopping";
  session: SessionInfo | null;
  /** A quick note taken from the recording in progress is open (D59). */
  quickNote?: QuickNoteMark | null;
};

/** Where a quick note taken from a recording in progress started (D59). */
export type QuickNoteMark = {
  /** Milliseconds into the recording. */
  startMs: number;
  startedAt: string;
};

/** What the quick note button did (`toggle_quick_note`, D59). */
export type QuickNoteOutcome = {
  /** `started` (its own recording), `marked` (start of a fragment) or `saved`. */
  action: "started" | "marked" | "saved";
  meetingId: string | null;
};

export type MeetingMeta = {
  id: string;
  /** Absent (old folders) means `meeting` (D59). */
  kind?: MeetingKind;
  /** For a quick note taken from a recording: that recording (D59). */
  sourceMeetingId?: string | null;
  title: string;
  startedAt: string;
  endedAt: string | null;
  durationMs: number;
  /** Who takes part, so the notes use their names. */
  participants: string[];
  /** Name given to each person detected when separating the voices (key: number). */
  speakerNames: Record<string, string>;
  /** Names the AI suggests for unnamed voices (D35), pending acceptance. */
  speakerSuggestions?: Record<string, string>;
  /** Corrections the AI suggests for the transcript (#4), until applied or dismissed. */
  correctionSuggestions?: SuggestedCorrection[];
  /** Notes template for this meeting, if it is not the default one. */
  template?: string | null;
  /** Template used for the notes; with "automatica" (Automatic), the one the AI picked (D36). */
  templateUsed?: string | null;
  /** File from the last automatic export to the folder set in Settings (D38). */
  exportedFile?: string | null;
  /** Where it was imported from, if it came from a URL (D52). */
  sourceUrl?: string | null;
};

/** A correction the AI suggests for the transcript (#4): `wrong` as the transcript writes it. */
export type SuggestedCorrection = { wrong: string; right: string };

/** A question asked to the meeting and its answer. */
export type Question = { question: string; answer: string; askedAt: string };

/** Notes template (`list_templates`). */
export type TemplateInfo = {
  id: string;
  name: string;
  description: string;
  /** What the AI is asked for; empty in "automatica" (Automatic). */
  structure: string;
  /** Written by the user (D37). */
  custom: boolean;
};

/** Template written by the user in Settings (D37). */
export type CustomTemplate = { id: string; name: string; description: string; structure: string };

export type MeetingSummary = MeetingMeta & {
  /** First lines of a quick note (its notes, or its transcript), for the list (D59). */
  preview?: string | null;
  hasNotes: boolean;
  segmentCount: number;
  /** Size of the saved audio, in bytes. */
  audioBytes: number;
};

/** Disk space used by meetings and models (`get_storage`). */
export type StorageInfo = {
  meetings: number;
  totalBytes: number;
  audioBytes: number;
  oldAudioBytes: number;
  oldAudioMeetings: number;
  modelsBytes: number;
};

export type MeetingDetail = {
  meta: MeetingMeta;
  segments: Segment[];
  notes: string | null;
  liveNotes: string | null;
  dir: string;
  /** Size of the saved audio, in bytes (0 if it was deleted). */
  audioBytes: number;
  /** What the app is doing with it now: separating the voices (the notes follow) or generating the notes. */
  processing: "voices" | "notes" | null;
};

/** What the user chose in one AI connector; empty fields use the connector's default (D60). */
export type ConnectorConfig = {
  baseUrl: string;
  model: string;
  /** Reasoning (effort) level. */
  reasoning: string;
};

export type Settings = {
  /** Generate notes with AI. When off, the app only transcribes. */
  notesEnabled: boolean;
  /** Id of the AI connector (`list_connectors`). */
  notesProvider: string;
  /** Settings of each connector, by id (missing: all defaults). */
  connectors: Record<string, ConnectorConfig>;
  /** Generate the notes on their own after each recording, import or re-transcription (D82); off for new installs. */
  autoNotes: boolean;
  /** Partial notes during a recording, every `liveNotesIntervalMin` minutes. */
  liveNotes: boolean;
  liveNotesIntervalMin: number;
  notesInstructions: string;
  /** Proper names and common terms, so the AI can fix the transcript. */
  vocabulary: string;
  /** Name of the person using the app, so the notes use it instead of "Me". */
  userName: string;
  /** Separate the voices in "Others" when each recording ends. */
  diarizationEnabled: boolean;
  /** Default notes template. */
  defaultTemplate: string;
  /** Notes templates written by the user (D37). */
  customTemplates: CustomTemplate[];
  /** Folder each meeting is exported to when its notes are generated (D38); empty: no export. */
  exportFolder: string;
  /** Transcription model (D40). */
  speechModel: string;
  /** Transcription language for Whisper ("ca", "es"…); empty: automatic. */
  transcriptionLanguage: string;
  /** Languages the user speaks, used to recommend models. */
  languages: string[];
  /** App language ("en", "es"…); empty: the system's (D48). The AI notes use it too. */
  appLanguage: string;
  /** The microphone to record, by device name; empty: the system's default. */
  microphone: string;
  /** Fixes for words the transcription gets wrong, one `wrong = right` per line, applied to the transcript itself. */
  corrections: string;
  /** Offer to record when a watched app opens the microphone, and stop when the call ends (D64). */
  meetingDetection: boolean;
  /** The apps that count as a meeting (ids from `list_meeting_apps`). */
  detectionApps: string[];
  /** The first-run setup was finished or skipped (D84). */
  setupDone: boolean;
  /** Settings format version (managed by the core). */
  version: number;
};

/** One source in the setup's sound test (D84). */
export type SourceCheck = { opened: boolean; heard: boolean; error: string | null };
export type AudioCheck = { mic: SourceCheck; system: SourceCheck };

export type FieldKind = "apiKey" | "baseUrl" | "model" | "reasoning";

export type ConnectorField = {
  kind: FieldKind;
  /** Used while the setting is empty. */
  default: string;
  required: boolean;
  /** Model: suggestions. Reasoning: the levels. */
  options: string[];
  /** Base URL: well-known servers. */
  presets: { label: string; url: string }[];
  /** API key: Keychain account. */
  secretAccount: string | null;
};

/** An AI connector, as the core describes it (`list_connectors`, D60). */
export type ConnectorInfo = {
  id: string;
  /** `cli` runs a program on the computer; `http` calls an API. */
  kind: "cli" | "http";
  /** Translation keys. */
  nameKey: string;
  descriptionKey: string;
  fields: ConnectorField[];
  /** It can list its models when tested. */
  listsModels: boolean;
};

/** Result of "Test connection" (`check_notes_provider`). */
export type ProviderCheck = {
  status: "ok" | "warning" | "error";
  message: string;
  /** Available models to choose from (empty if not applicable). */
  models: string[];
};

/** Which API keys are saved in the Keychain, by Keychain account. */
export type SecretsStatus = Record<string, boolean>;

// ── Events ───────────────────────────────────────────────────────────────────

export type AudioLevelEvent = { mic: number; system: number };

export type TranscriptSegmentEvent = {
  meetingId: string;
  segment: Segment;
  isFinal: boolean;
};

export type SegmentRemovedEvent = { meetingId: string; id: string };

/** Show a view, from the menu bar icon menu. */
export type NavigateEvent = {
  view: "settings" | "meetings" | "meeting" | "notes" | "note";
  meetingId: string | null;
};

/** A quick note has been saved (D59). */
export type QuickNoteSavedEvent = { meetingId: string; title: string };

export type LiveNotesEvent = { meetingId: string; markdown: string };

export type NotesStatusEvent = {
  meetingId: string;
  status: "generating" | "ready" | "error";
  error: string | null;
};

/** Progress of "Import audio" (D39) and "Import from URL" (D52). */
export type ImportProgressEvent = {
  file: string;
  /** `preparing` (fetching yt-dlp) and `downloading` (the audio) only happen when importing a URL. */
  stage: "preparing" | "downloading" | "decoding" | "transcribing" | "done" | "error";
  /** From 0 to 1 while preparing, downloading or transcribing. */
  progress: number;
  meetingId: string | null;
  error: string | null;
};

/** A transcription model from the catalog (D40). */
export type SpeechModelInfo = {
  id: string;
  name: string;
  description: string;
  engine: "parakeet" | "whisper";
  /** Rough grade for Spanish, English and Catalan. */
  grades: { language: string; grade: string }[];
  /** Languages it handles among those offered as preferred. */
  languages: string[];
  /** From 1 (slow) to 4 (very fast). */
  speed: number;
  sizeBytes: number;
  downloaded: boolean;
  /** Usable on this system (Whisper needs macOS or Windows). */
  available: boolean;
  /** Runs on the CPU only on this system (Whisper on Windows): slow, above all live. */
  cpuOnly: boolean;
  tag: string | null;
};

/** A meeting app that detection can watch (D64). */
export type MeetingAppInfo = {
  id: string;
  name: string;
};

/** What the meeting detection panel shows (D64). `stopAt` is in milliseconds since the epoch. */
export type DetectionPanel =
  | { kind: "hidden" }
  | { kind: "offer"; app: string }
  | { kind: "ending"; app: string; stopAt: number };

/** An input device for "Microphone" in Settings. */
export type Microphone = {
  name: string;
  /** The system's default input right now. */
  isDefault: boolean;
};

/** Settings → "Connect your AI" (D85): the program to start with `--mcp`, and each client's setup. */
export type McpSetup = {
  command: string;
  args: string[];
  claudeDesktop: string;
  claudeCode: string;
  codex: string;
  gemini: string;
  /** The commands are for Command Prompt. */
  windows: boolean;
  /** Running from a disk image or App Translocation: the path will not last. */
  temporary: boolean;
};
