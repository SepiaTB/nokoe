/**
 * Tipos compartidos con el núcleo (Rust). Deben coincidir con los `struct` de
 * `src-tauri/src` (serde en camelCase).
 * Contrato completo: docs/architecture.md
 */

export type Channel = "mic" | "system";

export type Segment = {
  id: string;
  channel: Channel;
  startMs: number;
  endMs: number;
  text: string;
  /** Eco del audio del sistema captado por el micro: no se muestra ni cuenta para las notas. */
  echo: boolean;
  /** Persona que habla (frases del sistema con las voces separadas), desde 0. */
  speaker?: number | null;
};

export type AppInfo = {
  name: string;
  version: string;
  toggleShortcut: string;
  recordShortcut: string;
  meetingsDir: string;
  /** Carpeta de los logs (Acerca de). */
  logsDir: string;
};

export type ModelStatus = {
  ready: boolean;
  /** Están los modelos de separación de voces (opcionales). */
  diarizationReady: boolean;
  totalBytes: number;
  missingBytes: number;
  dir: string;
};

export type DownloadProgress = {
  file: string;
  downloadedBytes: number;
  totalBytes: number;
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

export type SessionInfo = {
  meetingId: string;
  title: string;
  startedAt: string;
  sources: SourceInfo[];
  warnings: string[];
};

export type RecordingStatus = {
  state: "idle" | "recording" | "stopping";
  session: SessionInfo | null;
};

export type MeetingMeta = {
  id: string;
  title: string;
  startedAt: string;
  endedAt: string | null;
  durationMs: number;
  /** Quienes participan, para que las notas usen sus nombres. */
  participants: string[];
  /** Nombre asignado a cada persona detectada al separar las voces (clave: número). */
  speakerNames: Record<string, string>;
  /** Nombres que sugiere la IA para las voces sin nombre (D35), pendientes de aceptar. */
  speakerSuggestions?: Record<string, string>;
  /** Plantilla de notas de esta reunión, si no es la de por defecto. */
  template?: string | null;
  /** Plantilla con la que se generaron las notas; con «Automática», la que eligió la IA (D36). */
  templateUsed?: string | null;
  /** Fichero de la última exportación automática a la carpeta de Ajustes (D38). */
  exportedFile?: string | null;
};

/** Una pregunta hecha a la reunión y su respuesta. */
export type Question = { question: string; answer: string; askedAt: string };

/** Plantilla de notas (`list_templates`). */
export type TemplateInfo = {
  id: string;
  name: string;
  description: string;
  /** Lo que se pide a la IA; vacía en «Automática». */
  structure: string;
  /** Escrita por el usuario (D37). */
  custom: boolean;
};

/** Plantilla escrita por el usuario en Ajustes (D37). */
export type CustomTemplate = { id: string; name: string; description: string; structure: string };

export type MeetingSummary = MeetingMeta & {
  hasNotes: boolean;
  segmentCount: number;
  /** Tamaño del audio guardado, en bytes. */
  audioBytes: number;
};

/** Espacio de las reuniones y los modelos (`get_storage`). */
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
  /** Tamaño del audio guardado, en bytes (0 si se borró). */
  audioBytes: number;
};

export type NotesProvider = "claude-cli" | "anthropic" | "local" | "openai-compatible";

export type Settings = {
  /** Generar notas con IA. Si está apagado, solo se transcribe. */
  notesEnabled: boolean;
  notesProvider: NotesProvider;
  anthropicModel: string;
  /** Modelo local (Ollama, LM Studio…), sin clave. */
  localBaseUrl: string;
  localModel: string;
  /** Otro servicio compatible con OpenAI (Gemini, OpenRouter, Groq…), con API key. */
  openaiBaseUrl: string;
  openaiModel: string;
  autoNotes: boolean;
  liveNotes: boolean;
  liveNotesIntervalMin: number;
  notesInstructions: string;
  /** Nombres propios y términos habituales, para que la IA corrija la transcripción. */
  vocabulary: string;
  /** Nombre de quien usa la app, para que las notas lo usen en lugar de «Yo». */
  userName: string;
  /** Separar las voces de «Otros» al terminar cada reunión. */
  diarizationEnabled: boolean;
  /** Plantilla de notas por defecto. */
  defaultTemplate: string;
  /** Plantillas de notas escritas por el usuario (D37). */
  customTemplates: CustomTemplate[];
  /** Carpeta a la que se exporta cada reunión al generar sus notas (D38); vacía: no se exporta. */
  exportFolder: string;
  /** Modelo de transcripción (D40). */
  speechModel: string;
  /** Idioma de la transcripción para Whisper («ca», «es»…); vacío: automático. */
  transcriptionLanguage: string;
  /** Idiomas que usa el usuario, para recomendar modelos. */
  languages: string[];
  /** Versión del formato de los ajustes (la gestiona el núcleo). */
  version: number;
};

export type SecretKind = "anthropic-api-key" | "openai-api-key";

/** Resultado de «Probar conexión» (`check_notes_provider`). */
export type ProviderCheck = {
  status: "ok" | "warning" | "error";
  message: string;
  /** Modelos disponibles, para elegir (vacío si no aplica). */
  models: string[];
};

export type SecretsStatus = {
  anthropicApiKey: boolean;
  openaiApiKey: boolean;
};

// ── Eventos ──────────────────────────────────────────────────────────────────

export type AudioLevelEvent = { mic: number; system: number };

export type TranscriptSegmentEvent = {
  meetingId: string;
  segment: Segment;
  isFinal: boolean;
};

export type SegmentRemovedEvent = { meetingId: string; id: string };

/** Mostrar una vista, desde el menú del icono de la barra. */
export type NavigateEvent = { view: "settings" | "meetings" | "meeting"; meetingId: string | null };

export type LiveNotesEvent = { meetingId: string; markdown: string };

export type NotesStatusEvent = {
  meetingId: string;
  status: "generating" | "ready" | "error";
  error: string | null;
};

/** Progreso de «Importar audio» (D39). */
export type ImportProgressEvent = {
  file: string;
  stage: "decoding" | "transcribing" | "done" | "error";
  /** De 0 a 1 mientras se transcribe. */
  progress: number;
  meetingId: string | null;
  error: string | null;
};

/** Un modelo de transcripción del catálogo (D40). */
export type SpeechModelInfo = {
  id: string;
  name: string;
  description: string;
  engine: "parakeet" | "whisper";
  /** Nota orientativa en castellano, inglés y catalán. */
  grades: { language: string; grade: string }[];
  /** Idiomas que sabe entre los que se ofrecen como preferidos. */
  languages: string[];
  /** De 1 (lento) a 4 (muy rápido). */
  speed: number;
  sizeBytes: number;
  downloaded: boolean;
  /** Se puede usar en este sistema (Whisper, de momento, solo en Mac). */
  available: boolean;
  tag: string | null;
};
