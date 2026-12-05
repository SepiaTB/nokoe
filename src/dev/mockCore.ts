/**
 * Simulated core for developing the UI in a regular browser
 * (`npm run dev` and open http://localhost:1420), without Tauri or a microphone.
 *
 * Only loaded in development and outside Tauri (see `main.tsx`). It mimics the commands
 * in `src-tauri/src/commands.rs` and emits the events of a sample recording.
 */
import pkg from "../../package.json";
import { effectiveLanguage, resolveLanguage } from "../i18n";
import { CONNECTORS } from "./connectors";
import type {
  MeetingDetail,
  MeetingSummary,
  ProviderCheck,
  RecordingStatus,
  Segment,
  SessionInfo,
  Settings,
} from "../types";

type Handler = (args: Record<string, unknown>) => unknown;
type Callback = (message: { event: string; id: number; payload: unknown }) => void;

const callbacks = new Map<number, Callback>();
const listeners = new Map<string, Set<number>>();
let nextId = 1;

function emit(event: string, payload: unknown) {
  for (const id of listeners.get(event) ?? []) {
    callbacks.get(id)?.({ event, id, payload });
  }
}

/** The system language, as the core resolves it. The sample content follows it, so
 * the screenshots for each README come out in its language; the core's messages
 * follow the app language, as in the real core. */
const SYSTEM_LANGUAGE = resolveLanguage(navigator.languages ?? [navigator.language]);

/** Sample content, the way a real meeting in each language would come out. */
const SAMPLES = {
  en: {
    script: [
      { channel: "mic", text: "Good morning, everyone. Let's start with the project status." },
      { channel: "system", text: "Sure. I'm on the audio capture and I'll have it ready on Thursday." },
      { channel: "mic", text: "Great. Has anyone had a chance to review the second quarter budget?" },
      { channel: "system", text: "Yes, I went through it yesterday. We still need to confirm the license costs." },
      { channel: "mic", text: "Okay, then let's leave that open until next week." },
    ],
    notes: `# Status of the notes project

## Summary
The team went over the project status and the second quarter budget.

## Decisions
- Confirm the license costs next week.

## Tasks
| Task | Owner | Date |
| --- | --- | --- |
| Finish the audio capture | Others | Thursday |
| Confirm the license costs | — | Next week |

## Topics
- Audio capture
- Second quarter budget
`,
    meetingTitle: "Team daily",
    recordingTitle: (date: string) => `Recording ${date}`,
    importedTitle: (file: string) => `Imported audio: ${file}`,
    urlTitle: "Big Buck Bunny - Official Blender Foundation Short Film",
    invalidUrl: "That is not a valid web address",
    mic: "MacBook Pro Microphone",
    speakers: "MacBook Pro Speakers",
    answer: "According to the transcript, **the audio capture** will be ready on Thursday [00:06]. No dates were given for the rest.",
    names: ["Laura", "James", "Carla", "Dan"],
    cliInstalled: (name: string) => `${name} 2.1.334 installed. It will use the session you are signed in to.`,
    connected: (n: number) => `Connected (${n} models available).`,
    notListed: (n: number, model: string) => `Connected (${n} models available), but “${model}” is not on the list.`,
    chooseModel: (n: number) => `Connected (${n} models available). Choose a model.`,
    keyMissing: (name: string) => `The API key for ${name} is missing. Add it in Settings.`,
    localNotResponding: (url: string) => `${url} is not responding. Is Ollama or LM Studio open?`,
    codexNotFound: "Codex CLI can't be found. Install it with `npm i -g @openai/codex` and run `codex` once to sign in.",
    notFound: "Transcript not found",
  },
  es: {
    script: [
      { channel: "mic", text: "Buenos días a todos, empezamos con el estado del proyecto." },
      { channel: "system", text: "Perfecto. Yo me encargo de la captura de audio y lo tendré listo el jueves." },
      { channel: "mic", text: "Genial. ¿Alguien ha podido revisar el presupuesto del segundo trimestre?" },
      { channel: "system", text: "Sí, lo revisé ayer. Nos falta confirmar el coste de las licencias." },
      { channel: "mic", text: "Vale, entonces lo dejamos como pendiente para la semana que viene." },
    ],
    notes: `# Estado del proyecto de notas

## Resumen
Se repasó el estado del proyecto y el presupuesto del segundo trimestre.

## Decisiones
- Dejar la confirmación del coste de licencias para la semana que viene.

## Tareas
| Tarea | Responsable | Fecha |
| --- | --- | --- |
| Terminar la captura de audio | Otros | Jueves |
| Confirmar coste de licencias | — | Próxima semana |

## Temas tratados
- Captura de audio
- Presupuesto del segundo trimestre
`,
    meetingTitle: "Daily del equipo",
    recordingTitle: (date: string) => `Grabación del ${date}`,
    importedTitle: (file: string) => `Audio importado: ${file}`,
    urlTitle: "Big Buck Bunny - Cortometraje oficial de la Fundación Blender",
    invalidUrl: "No es una dirección web válida",
    mic: "Micrófono del MacBook Pro",
    speakers: "Altavoces del MacBook Pro",
    answer: "Según la transcripción, **la captura de audio** estará lista el jueves [00:06]. No se habló de fechas para lo demás.",
    names: ["Laura", "Iker", "Carla", "Dani"],
    cliInstalled: (name: string) => `${name} 2.1.334 instalado. Usará la sesión que tengas iniciada.`,
    connected: (n: number) => `Conectado (${n} modelos disponibles).`,
    notListed: (n: number, model: string) => `Conectado (${n} modelos disponibles), pero «${model}» no está en la lista.`,
    chooseModel: (n: number) => `Conectado (${n} modelos disponibles). Elige un modelo.`,
    keyMissing: (name: string) => `Falta la API key de ${name}. Añádela en Ajustes.`,
    localNotResponding: (url: string) => `No responde ${url}. ¿Está abierto Ollama o LM Studio?`,
    codexNotFound: "No se encuentra Codex CLI. Instálalo con `npm i -g @openai/codex` y ejecuta `codex` una vez para iniciar sesión.",
    notFound: "No se encontró la transcripción",
  },
};
const sample = (lang: string) => (lang === "es" ? SAMPLES.es : SAMPLES.en);
const SAMPLE = sample(SYSTEM_LANGUAGE);
/** Texts of the core in the app language, which can change in Settings. */
const messages = () => sample(effectiveLanguage(settings.appLanguage, SYSTEM_LANGUAGE));
const SCRIPT = SAMPLE.script as { channel: "mic" | "system"; text: string }[];
const NOTES = SAMPLE.notes;

let settings: Settings = {
  notesEnabled: true,
  notesProvider: "claude-cli",
  connectors: {},
  autoNotes: true,
  liveNotes: false,
  liveNotesIntervalMin: 3,
  notesInstructions: "",
  vocabulary: "",
  userName: "",
  diarizationEnabled: true,
  defaultTemplate: "automatica",
  customTemplates: [],
  exportFolder: "",
  speechModel: "parakeet-v3",
  transcriptionLanguage: "",
  languages: ["es", "en"],
  appLanguage: "",
  version: 1,
};

const TEMPLATES = [
  { id: "automatica", name: "Automática", description: "La IA elige la estructura que encaja con cada reunión" , structure: "", custom: false },
  { id: "reunion", name: "Reunión", description: "Resumen, decisiones, tareas, preguntas abiertas y temas" , structure: `# <Título>\n\n## Resumen\nLo esencial.\n\n## Tareas\nTabla Tarea | Responsable | Fecha.`, custom: false },
  { id: "daily", name: "Daily o seguimiento", description: "Por persona: qué hizo, qué hará y bloqueos" , structure: `# <Título>\n\n## Resumen\nLo esencial.\n\n## Tareas\nTabla Tarea | Responsable | Fecha.`, custom: false },
  { id: "uno-a-uno", name: "1:1", description: "Temas, feedback, acuerdos y próximos temas" , structure: `# <Título>\n\n## Resumen\nLo esencial.\n\n## Tareas\nTabla Tarea | Responsable | Fecha.`, custom: false },
  { id: "entrevista", name: "Entrevista", description: "Puntos clave y siguientes pasos" , structure: `# <Título>\n\n## Resumen\nLo esencial.\n\n## Tareas\nTabla Tarea | Responsable | Fecha.`, custom: false },
  { id: "charla", name: "Charla, clase o podcast", description: "Ideas clave y para profundizar" , structure: `# <Título>\n\n## Resumen\nLo esencial.\n\n## Tareas\nTabla Tarea | Responsable | Fecha.`, custom: false },
  { id: "preguntas", name: "Preguntas frecuentes", description: "Las preguntas que surgieron, con su respuesta" , structure: `# <Título>\n\n## Resumen\nLo esencial.\n\n## Tareas\nTabla Tarea | Responsable | Fecha.`, custom: false },
];

const SPEECH_MODELS = [
  {
    id: "parakeet-v3",
    name: "Parakeet v3",
    description: "El más rápido y preciso en 25 idiomas europeos. No sabe catalán",
    engine: "parakeet" as const,
    grades: [{ language: "es", grade: "A+" }, { language: "en", grade: "A-" }, { language: "ca", grade: "—" }],
    languages: ["es", "en", "fr", "de", "it", "pt"],
    speed: 4,
    sizeBytes: 670_384_103,
    downloaded: true,
    available: true,
    tag: null,
  },
  {
    id: "whisper-large-v3-turbo",
    name: "Whisper Large v3 Turbo",
    description: "Casi 100 idiomas, también catalán, euskera y gallego, con buena precisión",
    engine: "whisper" as const,
    grades: [{ language: "es", grade: "A+" }, { language: "en", grade: "A-" }, { language: "ca", grade: "B+" }],
    languages: ["es", "en", "ca", "eu", "gl", "fr", "de", "it", "pt"],
    speed: 3,
    sizeBytes: 574_041_195,
    downloaded: false,
    available: true,
    tag: "Recomendado",
  },
  {
    id: "whisper-small",
    name: "Whisper Small",
    description: "Ligero y con muchos idiomas, pero menos preciso",
    engine: "whisper" as const,
    grades: [{ language: "es", grade: "B+" }, { language: "en", grade: "B" }, { language: "ca", grade: "C" }],
    languages: ["es", "en", "ca", "eu", "gl", "fr", "de", "it", "pt"],
    speed: 3,
    sizeBytes: 264_464_607,
    downloaded: false,
    available: true,
    tag: null,
  },
  {
    id: "whisper-large-v3",
    name: "Whisper Large v3",
    description: "El más preciso en catalán y otros idiomas, pero más lento",
    engine: "whisper" as const,
    grades: [{ language: "es", grade: "A+" }, { language: "en", grade: "A-" }, { language: "ca", grade: "A-" }],
    languages: ["es", "en", "ca", "eu", "gl", "fr", "de", "it", "pt"],
    speed: 1,
    sizeBytes: 1_081_140_203,
    downloaded: false,
    available: true,
    tag: "Más preciso",
  },
];

const secrets: Record<string, boolean> = { "anthropic-api-key": false, "openai-api-key": false };
let autostart = false;

const MOCK_NAMES: Record<string, string> = {
  "claude-cli": "Claude Code",
  "codex-cli": "Codex CLI",
  "agy-cli": "Antigravity CLI",
  anthropic: "Claude API",
  "openai-compatible": "Another service",
};

/** Mimics `check_notes_provider`: the CLIs installed (Codex is not), Ollama running on 11434. */
function mockCheck(s: Settings): ProviderCheck {
  const connector = CONNECTORS.find((c) => c.id === s.notesProvider);
  if (!connector) return { status: "error", message: `Unknown AI provider: ${s.notesProvider}`, models: [] };
  const saved = s.connectors[connector.id];
  const value = (kind: "model" | "baseUrl") =>
    saved?.[kind]?.trim() || connector.fields.find((f) => f.kind === kind)?.default || "";
  const model = value("model");
  const withModels = (models: string[]): ProviderCheck => ({
    status: model && models.includes(model) ? "ok" : "warning",
    message: model
      ? models.includes(model)
        ? messages().connected(models.length)
        : messages().notListed(models.length, model)
      : messages().chooseModel(models.length),
    models,
  });
  const name = MOCK_NAMES[connector.id] ?? connector.id;
  const keyField = connector.fields.find((f) => f.kind === "apiKey");
  if (keyField?.required && !secrets[keyField.secretAccount ?? ""]) {
    return { status: "error", message: messages().keyMissing(name), models: [] };
  }
  switch (connector.id) {
    case "claude-cli":
      return { status: "ok", message: messages().cliInstalled(name), models: [] };
    case "codex-cli":
      return { status: "error", message: messages().codexNotFound, models: [] };
    case "agy-cli":
      return { status: "ok", message: messages().cliInstalled(name), models: ["claude-sonnet-5-5", "gemini-4-carbon", "gemini-4-neon"] };
    case "anthropic":
      return withModels(["claude-haiku-5-5", "claude-opus-5-5", "claude-sonnet-5-5"]);
    case "local":
      return value("baseUrl").includes("11434")
        ? withModels(["llama3.1:8b", "qwen3:14b"])
        : { status: "error", message: messages().localNotResponding(value("baseUrl")), models: [] };
    default:
      return withModels(["gemini-flash", "gemini-pro"]);
  }
}

const meetings = new Map<string, MeetingDetail>();
const questions = new Map<string, { question: string; answer: string; askedAt: string }[]>();
let recording: RecordingStatus = { state: "idle", session: null };
let timers: number[] = [];

function addMeeting(id: string, title: string, minutesAgo: number, segments: Segment[], notes: string | null) {
  const startedAt = new Date(Date.now() - minutesAgo * 60_000).toISOString();
  meetings.set(id, {
    meta: { id, title, startedAt, endedAt: new Date().toISOString(), durationMs: 23 * 60_000, participants: [], speakerNames: {} },
    segments,
    notes,
    liveNotes: null,
    dir: `/Users/demo/Library/Application Support/com.meetingnotes.desktop/meetings/${id}`,
    audioBytes: 84_000_000,
  });
}

addMeeting(
  "2026-12-02_101500",
  SAMPLE.meetingTitle,
  60 * 24,
  SCRIPT.map((s, i) => ({ id: `${s.channel}-${i}`, channel: s.channel, startMs: i * 6_000, endMs: i * 6_000 + 5_000, text: s.text, echo: false })),
  NOTES,
);

function startScript(session: SessionInfo) {
  timers.push(
    window.setInterval(() => {
      emit("audio-level", { mic: Math.random() * 0.7, system: Math.random() * 0.8 });
    }, 100),
  );
  SCRIPT.forEach((line, i) => {
    const words = line.text.split(" ");
    const start = 1_500 + i * 5_000;
    const id = `${line.channel}-${i}`;
    for (let n = 3; n < words.length; n += 3) {
      timers.push(
        window.setTimeout(() => {
          emit("transcript-segment", {
            meetingId: session.meetingId,
            isFinal: false,
            segment: { id, channel: line.channel, startMs: start, endMs: start + n * 300, text: words.slice(0, n).join(" "), echo: false },
          });
        }, start + n * 300),
      );
    }
    timers.push(
      window.setTimeout(() => {
        emit("transcript-segment", {
          meetingId: session.meetingId,
          isFinal: true,
          segment: { id, channel: line.channel, startMs: start, endMs: start + words.length * 300, text: line.text, echo: false },
        });
      }, start + words.length * 300 + 600),
    );
  });
}

const handlers: Record<string, Handler> = {
  get_app_info: () => ({
    name: "meeting-notes",
    version: `${pkg.version}-dev`,
    toggleShortcut: "Ctrl+⌥+N",
    recordShortcut: "Ctrl+⌥+R",
    meetingsDir: "/Users/demo/Library/Application Support/com.meetingnotes.desktop/meetings",
    logsDir: "/Users/demo/Library/Logs/com.meetingnotes.desktop",
    systemLanguage: SYSTEM_LANGUAGE,
  }),
  get_model_status: () => ({ ready: true, diarizationReady: true, totalBytes: 672_427_325, missingBytes: 0, dir: "/models" }),
  download_models: () => undefined,
  get_engine_status: () => ({ state: "ready", engineName: "Parakeet TDT v3", error: null }),
  get_recording_status: () => recording,
  start_recording: () => {
    const session: SessionInfo = {
      meetingId: new Date().toISOString().slice(0, 19).replace(/[-:T]/g, ""),
      title: messages().recordingTitle(new Date().toISOString().slice(0, 16).replace("T", " ")),
      startedAt: new Date().toISOString(),
      sources: [
        { channel: "mic", sampleRate: 48_000, deviceName: SAMPLE.mic },
        { channel: "system", sampleRate: 48_000, deviceName: SAMPLE.speakers },
      ],
      warnings: [],
    };
    recording = { state: "recording", session };
    emit("recording-state", recording);
    startScript(session);
    return session;
  },
  stop_recording: async () => {
    timers.forEach((t) => window.clearTimeout(t));
    timers = [];
    const session = recording.session!;
    recording = { state: "stopping", session };
    emit("recording-state", recording);
    await new Promise((r) => setTimeout(r, 800));
    recording = { state: "idle", session: null };
    emit("recording-state", recording);
    addMeeting(session.meetingId, session.title, 0, [], null);
    emit("meetings-changed", null);
    return meetings.get(session.meetingId)!.meta;
  },
  list_meetings: ({ query }): MeetingSummary[] => {
    const q = typeof query === "string" ? query.toLowerCase() : "";
    return [...meetings.values()]
      .filter(
        (m) =>
          !q ||
          m.meta.title.toLowerCase().includes(q) ||
          (m.notes ?? "").toLowerCase().includes(q) ||
          m.segments.some((s) => s.text.toLowerCase().includes(q)),
      )
      .map((m) => ({ ...m.meta, hasNotes: !!m.notes, segmentCount: m.segments.length, audioBytes: m.audioBytes }))
      .sort((a, b) => b.startedAt.localeCompare(a.startedAt));
  },
  delete_meeting: ({ id }) => {
    meetings.delete(id as string);
    emit("meetings-changed", null);
  },
  get_meeting: ({ id }) => {
    const m = meetings.get(id as string);
    if (!m) throw messages().notFound;
    return m;
  },
  list_templates: () => [
    ...TEMPLATES,
    ...settings.customTemplates.map((t) => ({ ...t, custom: true })),
  ],
  "plugin:dialog|save": () => "/Users/demo/Documents/Obsidian/Reunión.md",
  "plugin:dialog|open": ({ options }) =>
    (options as { directory?: boolean }).directory
      ? "/Users/demo/Documents/Obsidian/Reuniones"
      : "/Users/demo/Downloads/Nota de voz.m4a",
  export_meeting: () => undefined,
  get_storage: ({ days }) => {
    const all = [...meetings.values()];
    const limit = Date.now() - (days as number) * 86_400_000;
    const old = all.filter((m) => Date.parse(m.meta.startedAt) < limit && m.audioBytes > 0);
    const audio = all.reduce((n, m) => n + m.audioBytes, 0);
    return {
      meetings: all.length,
      totalBytes: audio + all.length * 40_000,
      audioBytes: audio,
      oldAudioBytes: old.reduce((n, m) => n + m.audioBytes, 0),
      oldAudioMeetings: old.length,
      modelsBytes: 707_703_845,
    };
  },
  delete_meeting_audio: ({ id }) => {
    const m = meetings.get(id as string)!;
    const freed = m.audioBytes;
    m.audioBytes = 0;
    return freed;
  },
  delete_old_audio: () => 0,
  get_questions: ({ id }) => questions.get(id as string) ?? [],
  ask_meeting: async ({ id, question }) => {
    await new Promise((r) => setTimeout(r, 900));
    const list = [...(questions.get(id as string) ?? [])];
    list.push({
      question: question as string,
      answer: SAMPLE.answer,
      askedAt: new Date().toISOString(),
    });
    questions.set(id as string, list);
    return list;
  },
  clear_questions: ({ id }) => {
    questions.delete(id as string);
  },
  set_meeting_template: ({ id, template }) => {
    const m = meetings.get(id as string)!;
    m.meta.template = (template as string | null) ?? null;
    return m.meta;
  },
  diarize_meeting: async ({ id }) => {
    await new Promise((r) => setTimeout(r, 800));
    const m = meetings.get(id as string)!;
    let n = 0;
    for (const s of m.segments) if (s.channel === "system") s.speaker = n++ % 2;
    return 2;
  },
  accept_speaker_suggestions: ({ id }) => {
    const m = meetings.get(id as string)!;
    for (const [n, name] of Object.entries(m.meta.speakerSuggestions ?? {})) m.meta.speakerNames[n] ??= name;
    m.meta.speakerSuggestions = {};
    return m.meta;
  },
  dismiss_speaker_suggestion: ({ id, speaker }) => {
    const m = meetings.get(id as string)!;
    delete m.meta.speakerSuggestions?.[String(speaker)];
    return m.meta;
  },
  set_speaker_name: ({ id, speaker, name }) => {
    const m = meetings.get(id as string)!;
    delete m.meta.speakerSuggestions?.[String(speaker)];
    if ((name as string).trim()) m.meta.speakerNames[String(speaker)] = (name as string).trim();
    else delete m.meta.speakerNames[String(speaker)];
    return m.meta;
  },
  set_participants: ({ id, participants }) => {
    const m = meetings.get(id as string)!;
    m.meta.participants = participants as string[];
    return m.meta;
  },
  rename_meeting: ({ id, title }) => {
    const m = meetings.get(id as string)!;
    m.meta.title = title as string;
    return m.meta;
  },
  generate_notes: async ({ id }) => {
    emit("notes-status", { meetingId: id, status: "generating", error: null });
    await new Promise((r) => setTimeout(r, 1_500));
    const m = meetings.get(id as string)!;
    m.notes = NOTES;
    // With "automatica" (Automatic), the AI picks the template (D36); the sample notes use the meeting one.
    const template = m.meta.template ?? settings.defaultTemplate;
    m.meta.templateUsed = template === "automatica" ? "reunion" : template;
    // Like the real AI: suggests names for the voices that don't have one (D35).
    const names = SAMPLE.names;
    const voices = [...new Set(m.segments.map((s) => s.speaker).filter((s): s is number => s != null))];
    m.meta.speakerSuggestions = Object.fromEntries(
      voices.filter((n) => !m.meta.speakerNames[String(n)]).map((n) => [String(n), names[n % names.length]]),
    );
    emit("notes-status", { meetingId: id, status: "ready", error: null });
    return NOTES;
  },
  open_meeting_folder: () => undefined,
  open_meetings_folder: () => undefined,
  open_logs_folder: () => undefined,
  list_speech_models: () => SPEECH_MODELS,
  download_speech_model: async ({ id }) => {
    for (const p of [0.1, 0.35, 0.6, 0.85, 1]) {
      emit("model-download", { file: "whisper", downloadedBytes: p * 574_041_195, totalBytes: 574_041_195 });
      await new Promise((r) => setTimeout(r, 350));
    }
    SPEECH_MODELS.find((m) => m.id === id)!.downloaded = true;
  },
  delete_speech_model: ({ id }) => {
    SPEECH_MODELS.find((m) => m.id === id)!.downloaded = false;
  },
  retranscribe_meeting: async ({ id, model }) => {
    const name = SPEECH_MODELS.find((m) => m.id === model)?.name ?? String(model);
    for (const progress of [0, 0.3, 0.6, 1]) {
      emit("retranscribe-progress", { file: name, stage: "transcribing", progress, meetingId: id, error: null });
      await new Promise((r) => setTimeout(r, 400));
    }
    emit("retranscribe-progress", { file: name, stage: "done", progress: 1, meetingId: id, error: null });
    return meetings.get(id as string)!.segments.length;
  },
  import_extensions: () => ["m4a", "mp3", "wav"],
  import_audio: async ({ path }) => {
    const file = String(path).split("/").pop() ?? "audio.m4a";
    const id = `${new Date().toISOString().slice(0, 10)}_importada`;
    emit("import-progress", { file, stage: "decoding", progress: 0, meetingId: null, error: null });
    await new Promise((r) => setTimeout(r, 600));
    for (const progress of [0.2, 0.5, 0.8, 1]) {
      emit("import-progress", { file, stage: "transcribing", progress, meetingId: id, error: null });
      await new Promise((r) => setTimeout(r, 400));
    }
    meetings.set(id, structuredClone(meetings.values().next().value!));
    const m = meetings.get(id)!;
    m.meta = { ...m.meta, id, title: messages().importedTitle(file), speakerNames: {}, speakerSuggestions: {} };
    emit("import-progress", { file, stage: "done", progress: 1, meetingId: id, error: null });
    emit("meetings-changed", null);
    return id;
  },
  import_url: async ({ url }) => {
    const address = String(url);
    if (!/^https?:\/\/\S+$/.test(address)) throw new Error(messages().invalidUrl);
    const id = `${new Date().toISOString().slice(0, 10)}_url`;
    emit("import-progress", { file: address, stage: "preparing", progress: 0, meetingId: null, error: null });
    for (const progress of [0.5, 1]) {
      await new Promise((r) => setTimeout(r, 400));
      emit("import-progress", { file: address, stage: "preparing", progress, meetingId: null, error: null });
    }
    for (const progress of [0.3, 0.7, 1]) {
      emit("import-progress", { file: address, stage: "downloading", progress, meetingId: null, error: null });
      await new Promise((r) => setTimeout(r, 400));
    }
    emit("import-progress", { file: messages().urlTitle, stage: "decoding", progress: 0, meetingId: null, error: null });
    await new Promise((r) => setTimeout(r, 400));
    for (const progress of [0.2, 0.5, 0.8, 1]) {
      emit("import-progress", { file: messages().urlTitle, stage: "transcribing", progress, meetingId: id, error: null });
      await new Promise((r) => setTimeout(r, 400));
    }
    meetings.set(id, structuredClone(meetings.values().next().value!));
    const m = meetings.get(id)!;
    m.meta = { ...m.meta, id, title: messages().urlTitle, sourceUrl: address, speakerNames: {}, speakerSuggestions: {} };
    emit("import-progress", { file: messages().urlTitle, stage: "done", progress: 1, meetingId: id, error: null });
    emit("meetings-changed", null);
    return id;
  },
  "plugin:opener|open_url": () => undefined,
  "plugin:autostart|is_enabled": () => autostart,
  "plugin:autostart|enable": () => {
    autostart = true;
  },
  "plugin:autostart|disable": () => {
    autostart = false;
  },
  get_settings: () => settings,
  save_settings: ({ settings: s }) => (settings = s as Settings),
  get_secrets_status: () => secrets,
  set_secret: ({ args }) => {
    const { account, value } = args as { account: string; value: string };
    secrets[account] = !!value.trim();
    return { ...secrets };
  },
  list_connectors: () => CONNECTORS,
  check_notes_provider: async ({ settings: s }) => {
    await new Promise((r) => setTimeout(r, 400));
    return mockCheck(s as Settings);
  },
  "plugin:event|listen": ({ event, handler }) => {
    const set = listeners.get(event as string) ?? new Set();
    set.add(handler as number);
    listeners.set(event as string, set);
    return handler;
  },
  "plugin:event|unlisten": ({ event, eventId }) => {
    listeners.get(event as string)?.delete(eventId as number);
  },
};

Object.assign(window, {
  __TAURI_INTERNALS__: {
    transformCallback: (callback: Callback) => {
      const id = nextId++;
      callbacks.set(id, callback);
      return id;
    },
    unregisterCallback: (id: number) => callbacks.delete(id),
    invoke: async (cmd: string, args: Record<string, unknown> = {}) => {
      const handler = handlers[cmd];
      if (!handler) throw `Mock command not implemented: ${cmd}`;
      return handler(args);
    },
  },
  __TAURI_EVENT_PLUGIN_INTERNALS__: {
    unregisterListener: () => undefined,
  },
});

console.info("meeting-notes: using the simulated core (src/dev/mockCore.ts)");
