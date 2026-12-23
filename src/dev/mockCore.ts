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
  MeetingKind,
  MeetingSummary,
  ProviderCheck,
  QuickNoteOutcome,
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
    quickNotes: [
      {
        title: "Writing a good prompt",
        minutesAgo: 90,
        notes: `# Writing a good prompt

- Start with the role and the goal, then the constraints.
- Give two or three examples of the output you expect.
- Say what to do when the information is missing instead of guessing.
`,
        script: [
          { channel: "system", text: "To write a good prompt, start by saying who the model is and what you want from it." },
          { channel: "system", text: "Then add two or three examples, and say what it should do if something is missing." },
        ],
      },
      {
        title: "Feedback on the onboarding flow",
        minutesAgo: 60 * 26,
        notes: `# Feedback on the onboarding flow

- Too many steps before the first result.
- The permissions screen needs a short explanation.
- Offer a sample recording to try it out.
`,
        script: [
          { channel: "system", text: "I liked the idea, but there are too many steps before you see anything." },
          { channel: "mic", text: "Noted. And the permissions screen?" },
          { channel: "system", text: "That one needs a short explanation of why you ask for the microphone." },
        ],
      },
    ],
    quickNoteTitle: (date: string) => `Quick note ${date}`,
    quickNoteResult: {
      title: "Quick note: next steps",
      notes: `# Next steps

- Finish the audio capture by Thursday.
- Confirm the license costs next week.
`,
    },
    recordingTitle: (date: string) => `Recording ${date}`,
    importedTitle: (file: string) => `Imported audio: ${file}`,
    urlTitle: "Big Buck Bunny - Official Blender Foundation Short Film",
    invalidUrl: "That is not a valid web address",
    mic: "MacBook Pro Microphone",
    speakers: "MacBook Pro Speakers",
    answer: "**The license costs**: they still have to be confirmed [00:18], and that was left for next week [00:24]. The audio capture already has a date: Thursday [00:06].",
    names: ["Laura", "James", "Carla", "Dan"],
    correction: { wrong: "audio capture", right: "AudioCapture" },
    cliInstalled: (name: string) => `${name} 2.1.334 installed. It will use the session you are signed in to.`,
    connected: (n: number) => `Connected (${n} models available).`,
    notListed: (n: number, model: string) => `Connected (${n} models available), but “${model}” is not on the list.`,
    chooseModel: (n: number) => `Connected (${n} models available). Choose a model.`,
    keyMissing: (name: string) => `The API key for ${name} is missing. Add it in Settings.`,
    localNotResponding: (url: string) => `${url} is not responding. Is Ollama or LM Studio open?`,
    codexNotFound: "Codex CLI can't be found. Install it with `brew install --cask codex` on a Mac or `npm i -g @openai/codex` on Windows, and run `codex` once to sign in.",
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
    quickNotes: [
      {
        title: "Cómo escribir un buen prompt",
        minutesAgo: 90,
        notes: `# Cómo escribir un buen prompt

- Empieza por el rol y el objetivo, y después las restricciones.
- Da dos o tres ejemplos del resultado que esperas.
- Di qué hacer cuando falta información, en lugar de que adivine.
`,
        script: [
          { channel: "system", text: "Para escribir un buen prompt, empieza diciendo quién es el modelo y qué quieres de él." },
          { channel: "system", text: "Después añade dos o tres ejemplos y di qué debe hacer si falta algo." },
        ],
      },
      {
        title: "Comentarios sobre el onboarding",
        minutesAgo: 60 * 26,
        notes: `# Comentarios sobre el onboarding

- Demasiados pasos antes del primer resultado.
- La pantalla de permisos necesita una explicación corta.
- Ofrecer una grabación de ejemplo para probar.
`,
        script: [
          { channel: "system", text: "Me gustó la idea, pero hay demasiados pasos antes de ver nada." },
          { channel: "mic", text: "Anotado. ¿Y la pantalla de permisos?" },
          { channel: "system", text: "Esa necesita una explicación corta de por qué pides el micrófono." },
        ],
      },
    ],
    quickNoteTitle: (date: string) => `Nota rápida del ${date}`,
    quickNoteResult: {
      title: "Nota rápida: siguientes pasos",
      notes: `# Siguientes pasos

- Terminar la captura de audio el jueves.
- Confirmar el coste de las licencias la semana que viene.
`,
    },
    recordingTitle: (date: string) => `Grabación del ${date}`,
    importedTitle: (file: string) => `Audio importado: ${file}`,
    urlTitle: "Big Buck Bunny - Cortometraje oficial de la Fundación Blender",
    invalidUrl: "No es una dirección web válida",
    mic: "Micrófono del MacBook Pro",
    speakers: "Altavoces del MacBook Pro",
    answer: "**El coste de las licencias**: falta confirmarlo [00:18], y se dejó para la semana que viene [00:24]. La captura de audio ya tiene fecha: el jueves [00:06].",
    names: ["Laura", "Iker", "Carla", "Dani"],
    correction: { wrong: "captura de audio", right: "AudioCapture" },
    cliInstalled: (name: string) => `${name} 2.1.334 instalado. Usará la sesión que tengas iniciada.`,
    connected: (n: number) => `Conectado (${n} modelos disponibles).`,
    notListed: (n: number, model: string) => `Conectado (${n} modelos disponibles), pero «${model}» no está en la lista.`,
    chooseModel: (n: number) => `Conectado (${n} modelos disponibles). Elige un modelo.`,
    keyMissing: (name: string) => `Falta la API key de ${name}. Añádela en Ajustes.`,
    localNotResponding: (url: string) => `No responde ${url}. ¿Está abierto Ollama o LM Studio?`,
    codexNotFound: "No se encuentra Codex CLI. Instálalo con `brew install --cask codex` en el Mac o `npm i -g @openai/codex` en Windows, y ejecuta `codex` una vez para iniciar sesión.",
    notFound: "No se encontró la transcripción",
  },
  ca: {
    script: [
      { channel: "mic", text: "Bon dia a tothom, comencem amb l'estat del projecte." },
      { channel: "system", text: "Perfecte. Jo m'encarrego de la captura d'àudio i la tindré llesta dijous." },
      { channel: "mic", text: "Genial. Algú ha pogut revisar el pressupost del segon trimestre?" },
      { channel: "system", text: "Sí, el vaig revisar ahir. Ens falta confirmar el cost de les llicències." },
      { channel: "mic", text: "D'acord, doncs ho deixem pendent per a la setmana que ve." },
    ],
    notes: `# Estat del projecte de notes

## Resum
Es va repassar l'estat del projecte i el pressupost del segon trimestre.

## Decisions
- Deixar la confirmació del cost de les llicències per a la setmana que ve.

## Tasques
| Tasca | Responsable | Data |
| --- | --- | --- |
| Acabar la captura d'àudio | Altres | Dijous |
| Confirmar el cost de les llicències | — | Setmana que ve |

## Temes tractats
- Captura d'àudio
- Pressupost del segon trimestre
`,
    meetingTitle: "Daily de l'equip",
    quickNotes: [
      {
        title: "Com escriure un bon prompt",
        minutesAgo: 90,
        notes: `# Com escriure un bon prompt

- Comença pel rol i l'objectiu, i després les restriccions.
- Dona dos o tres exemples del resultat que esperes.
- Digues què ha de fer quan falta informació, en lloc que endevini.
`,
        script: [
          { channel: "system", text: "Per escriure un bon prompt, comença dient qui és el model i què vols d'ell." },
          { channel: "system", text: "Després afegeix dos o tres exemples i digues què ha de fer si falta alguna cosa." },
        ],
      },
      {
        title: "Comentaris sobre l'onboarding",
        minutesAgo: 60 * 26,
        notes: `# Comentaris sobre l'onboarding

- Massa passos abans del primer resultat.
- La pantalla de permisos necessita una explicació curta.
- Oferir una gravació d'exemple per provar.
`,
        script: [
          { channel: "system", text: "M'ha agradat la idea, però hi ha massa passos abans de veure res." },
          { channel: "mic", text: "Anotat. I la pantalla de permisos?" },
          { channel: "system", text: "Aquesta necessita una explicació curta de per què demanes el micròfon." },
        ],
      },
    ],
    quickNoteTitle: (date: string) => `Nota ràpida del ${date}`,
    quickNoteResult: {
      title: "Nota ràpida: següents passos",
      notes: `# Següents passos

- Acabar la captura d'àudio dijous.
- Confirmar el cost de les llicències la setmana que ve.
`,
    },
    recordingTitle: (date: string) => `Gravació del ${date}`,
    importedTitle: (file: string) => `Àudio importat: ${file}`,
    urlTitle: "Big Buck Bunny - Curtmetratge oficial de la Fundació Blender",
    invalidUrl: "No és una adreça web vàlida",
    mic: "Micròfon del MacBook Pro",
    speakers: "Altaveus del MacBook Pro",
    answer: "**El cost de les llicències**: falta confirmar-lo [00:18], i es va deixar per a la setmana que ve [00:24]. La captura d'àudio ja té data: dijous [00:06].",
    names: ["Laura", "Iker", "Carla", "Dani"],
    correction: { wrong: "captura d'àudio", right: "AudioCapture" },
    cliInstalled: (name: string) => `${name} 2.1.334 instal·lat. Farà servir la sessió que tinguis iniciada.`,
    connected: (n: number) => `Connectat (${n} models disponibles).`,
    notListed: (n: number, model: string) => `Connectat (${n} models disponibles), però «${model}» no és a la llista.`,
    chooseModel: (n: number) => `Connectat (${n} models disponibles). Tria un model.`,
    keyMissing: (name: string) => `Falta l'API key de ${name}. Afegeix-la a Configuració.`,
    localNotResponding: (url: string) => `No respon ${url}. Està obert Ollama o LM Studio?`,
    codexNotFound: "No es troba Codex CLI. Instal·la'l amb `brew install --cask codex` al Mac o `npm i -g @openai/codex` a Windows, i executa `codex` una vegada per iniciar sessió.",
    notFound: "No s'ha trobat la transcripció",
  },
};
const sample = (lang: string) => (lang === "es" || lang === "ca" ? SAMPLES[lang] : SAMPLES.en);
const SAMPLE = sample(SYSTEM_LANGUAGE);
/** Texts of the core in the app language, which can change in Settings. */
const messages = () => sample(effectiveLanguage(settings.appLanguage, SYSTEM_LANGUAGE));
const SCRIPT = SAMPLE.script as { channel: "mic" | "system"; text: string }[];
const NOTES = SAMPLE.notes;

/** Show the first-run setup when `?setup` is in the URL (D84). */
const SETUP = new URLSearchParams(window.location.search).has("setup");
/** Start with no transcripts or notes, to see the start cards (D92), when `?empty` is in the URL. */
const EMPTY = new URLSearchParams(window.location.search).has("empty");

let settings: Settings = {
  notesEnabled: true,
  notesProvider: "claude-cli",
  connectors: {},
  autoNotes: false,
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
  microphone: "",
  corrections: "",
  meetingDetection: false,
  detectionApps: ["teams"],
  setupDone: !SETUP,
  version: 4,
};

/** Meeting detection (D64): the apps the Mac version offers. */
const MEETING_APPS = [
  { id: "teams", name: "Microsoft Teams" },
  { id: "zoom", name: "Zoom" },
  { id: "slack", name: "Slack" },
  { id: "webex", name: "Webex" },
  { id: "facetime", name: "FaceTime" },
  { id: "browsers", name: "Browsers" },
];

/** What `panel.html` shows in the browser: `?panel=ending` for the end of a call, else the offer. */
function mockDetectionPanel() {
  return new URLSearchParams(window.location.search).get("panel") === "ending"
    ? { kind: "ending", app: "Teams", stopAt: Date.now() + 20_000 }
    : { kind: "offer", app: "Teams" };
}

const TEMPLATES = [
  { id: "automatica", name: "Automática", description: "La IA elige la estructura que encaja con cada reunión" , structure: "", custom: false },
  { id: "reunion", name: "Reunión", description: "Resumen, decisiones, tareas, preguntas abiertas y temas" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Tasks\nTable Task | Owner | Date.`, custom: false },
  { id: "daily", name: "Daily o seguimiento", description: "Por persona: qué hizo, qué hará y bloqueos" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Tasks\nTable Task | Owner | Date.`, custom: false },
  { id: "uno-a-uno", name: "1:1", description: "Temas, feedback, acuerdos y próximos temas" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Tasks\nTable Task | Owner | Date.`, custom: false },
  { id: "entrevista", name: "Entrevista", description: "Puntos clave y siguientes pasos" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Tasks\nTable Task | Owner | Date.`, custom: false },
  { id: "clase", name: "Clase o formación", description: "Conceptos clave, ejemplos y qué repasar" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Key concepts\nEach one explained.`, custom: false },
  { id: "charla", name: "Charla o presentación", description: "Mensaje principal, ideas clave y conclusiones" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Key ideas\nOne per point.`, custom: false },
  { id: "podcast", name: "Podcast o conversación", description: "Quién dice qué, citas y temas" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Topics\nWhat each person says.`, custom: false },
  { id: "nota-de-voz", name: "Nota de voz", description: "Ideas y cosas por hacer" , structure: `# <Title>\n\n## Ideas\nOne per point.\n\n## To do\nA checklist.`, custom: false },
  { id: "preguntas", name: "Preguntas frecuentes", description: "Las preguntas que surgieron, con su respuesta" , structure: `# <Title>\n\n## Summary\nThe essentials.\n\n## Tasks\nTable Task | Owner | Date.`, custom: false },
];

// The core's lists (`WHISPER_LANGUAGES` and `PARAKEET_LANGUAGES` in models.rs, D91).
const WHISPER_LANGUAGES = [
  "en", "zh", "de", "es", "ru", "ko", "fr", "ja", "pt", "tr", "pl", "ca", "nl", "ar", "sv", "it", "id", "hi", "fi", "vi",
  "he", "uk", "el", "ms", "cs", "ro", "da", "hu", "ta", "no", "th", "ur", "hr", "bg", "lt", "la", "mi", "ml", "cy", "sk",
  "te", "fa", "lv", "bn", "sr", "az", "sl", "kn", "et", "mk", "br", "eu", "is", "hy", "ne", "mn", "bs", "kk", "sq", "sw",
  "gl", "mr", "pa", "si", "km", "sn", "yo", "so", "af", "oc", "ka", "be", "tg", "sd", "gu", "am", "yi", "lo", "uz", "fo",
  "ht", "ps", "tk", "nn", "mt", "sa", "lb", "my", "bo", "tl", "mg", "as", "tt", "haw", "ln", "ha", "ba", "jw", "su", "yue",
];
const PARAKEET_LANGUAGES = [
  "bg", "hr", "cs", "da", "nl", "en", "et", "fi", "fr", "de", "el", "hu", "it", "lv", "lt", "mt", "pl", "pt", "ro", "sk",
  "sl", "es", "sv", "ru", "uk",
];

const SPEECH_MODELS = [
  {
    id: "parakeet-v3",
    name: "Parakeet v3",
    description: "El más rápido y preciso en 25 idiomas europeos. No sabe catalán",
    engine: "parakeet" as const,
    grades: [{ language: "es", grade: "A+" }, { language: "en", grade: "A-" }, { language: "ca", grade: "—" }],
    languages: PARAKEET_LANGUAGES,
    speed: 4,
    sizeBytes: 670_384_103,
    downloaded: true,
    available: true,
    cpuOnly: false,
    tag: null,
  },
  {
    id: "whisper-large-v3-turbo",
    name: "Whisper Large v3 Turbo",
    description: "Casi 100 idiomas, también catalán, euskera y gallego, con buena precisión",
    engine: "whisper" as const,
    grades: [{ language: "es", grade: "A+" }, { language: "en", grade: "A-" }, { language: "ca", grade: "B+" }],
    languages: WHISPER_LANGUAGES,
    speed: 3,
    sizeBytes: 574_041_195,
    downloaded: false,
    available: true,
    cpuOnly: false,
    tag: "Recomendado",
  },
  {
    id: "whisper-small",
    name: "Whisper Small",
    description: "Ligero y con muchos idiomas, pero menos preciso",
    engine: "whisper" as const,
    grades: [{ language: "es", grade: "B+" }, { language: "en", grade: "B" }, { language: "ca", grade: "C" }],
    languages: WHISPER_LANGUAGES.filter((code) => code !== "yue"),
    speed: 3,
    sizeBytes: 264_464_607,
    downloaded: false,
    available: true,
    cpuOnly: false,
    tag: null,
  },
  {
    id: "whisper-large-v3",
    name: "Whisper Large v3",
    description: "El más preciso en catalán y otros idiomas, pero más lento",
    engine: "whisper" as const,
    grades: [{ language: "es", grade: "A+" }, { language: "en", grade: "A-" }, { language: "ca", grade: "A-" }],
    languages: WHISPER_LANGUAGES,
    speed: 1,
    sizeBytes: 1_081_140_203,
    downloaded: false,
    available: true,
    cpuOnly: false,
    tag: "Más preciso",
  },
];

let modelReady = !SETUP;
if (SETUP) {
  for (const m of SPEECH_MODELS) m.downloaded = false;
}

/** A model download is running, for `get_model_status` (the download card follows it). */
let modelDownloading = false;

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
let recording: RecordingStatus = { state: "idle", session: null, quickNote: null };
let timers: number[] = [];

function addMeeting(
  id: string,
  title: string,
  minutesAgo: number,
  segments: Segment[],
  notes: string | null,
  kind: MeetingKind = "meeting",
) {
  const startedAt = new Date(Date.now() - minutesAgo * 60_000).toISOString();
  meetings.set(id, {
    meta: {
      id,
      kind,
      title,
      startedAt,
      endedAt: new Date().toISOString(),
      durationMs: kind === "note" ? 40_000 : 23 * 60_000,
      participants: [],
      speakerNames: {},
    },
    segments,
    notes,
    liveNotes: null,
    dir: `/Users/demo/Library/Application Support/app.nokoe/meetings/${id}`,
    audioBytes: kind === "note" ? 1_300_000 : 84_000_000,
    processing: null,
  });
}

addMeeting(
  "2026-12-02_101500",
  SAMPLE.meetingTitle,
  60 * 24,
  SCRIPT.map((s, i) => ({ id: `${s.channel}-${i}`, channel: s.channel, startMs: i * 6_000, endMs: i * 6_000 + 5_000, text: s.text, echo: false })),
  NOTES,
);

SAMPLE.quickNotes.forEach((n, i) => {
  addMeeting(
    `2026-12-0${3 - i}_1${i}3000`,
    n.title,
    n.minutesAgo,
    n.script.map((s, j) => ({
      id: `${s.channel}-${j}`,
      channel: s.channel as "mic" | "system",
      startMs: j * 6_000,
      endMs: j * 6_000 + 5_000,
      text: s.text,
      echo: false,
    })),
    n.notes,
    "note",
  );
});

/** The sample transcript, copied for each import, also when the lists start empty. */
const IMPORT_TEMPLATE = structuredClone(meetings.get("2026-12-02_101500")!);
// A first run (`?setup`) or `?empty` has no transcripts or notes: the lists show their start cards (D92).
if (SETUP || EMPTY) meetings.clear();

/** Quick note (D59): a recording of its own, or a fragment of the one in progress. */
function saveQuickNote(startedAt: string, durationMs: number, sourceMeetingId: string | null) {
  const id = `${new Date().toISOString().slice(0, 19).replace(/[-:T]/g, "")}_nota`;
  const date = new Date(startedAt).toISOString().slice(0, 16).replace("T", " ");
  addMeeting(id, messages().quickNoteTitle(date), 0, [], null, "note");
  const m = meetings.get(id)!;
  m.meta.startedAt = startedAt;
  m.meta.durationMs = durationMs;
  m.meta.sourceMeetingId = sourceMeetingId;
  m.segments = SCRIPT.slice(0, 2).map((s, j) => ({
    id: `${s.channel}-${j}`,
    channel: s.channel,
    startMs: j * 5_000,
    endMs: j * 5_000 + 4_000,
    text: s.text,
    echo: false,
  }));
  m.audioBytes = sourceMeetingId ? 0 : 900_000;
  emit("quick-note-saved", { meetingId: id, title: m.meta.title });
  emit("meetings-changed", null);
  // The AI cleanup arrives a moment later, with its title.
  window.setTimeout(() => {
    m.notes = messages().quickNoteResult.notes;
    m.meta.title = messages().quickNoteResult.title;
    emit("meetings-changed", null);
  }, 1_200);
  return id;
}

function setRecording(next: RecordingStatus) {
  recording = next;
  emit("recording-state", recording);
}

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

function startSession(kind: MeetingKind): SessionInfo {
  const now = new Date();
  const date = now.toISOString().slice(0, 16).replace("T", " ");
  const session: SessionInfo = {
    meetingId: now.toISOString().slice(0, 19).replace(/[-:T]/g, ""),
    kind,
    title: kind === "note" ? messages().quickNoteTitle(date) : messages().recordingTitle(date),
    startedAt: now.toISOString(),
    sources: [
      { channel: "mic", sampleRate: 48_000, deviceName: SAMPLE.mic },
      { channel: "system", sampleRate: 48_000, deviceName: SAMPLE.speakers },
    ],
    warnings: [],
  };
  setRecording({ state: "recording", session, quickNote: null });
  startScript(session);
  return session;
}

const handlers: Record<string, Handler> = {
  get_app_info: () => ({
    name: "Nokoe",
    version: `${pkg.version}-dev`,
    toggleShortcut: "Ctrl+⌥+N",
    recordShortcut: "Ctrl+⌥+R",
    quickNoteShortcut: "Ctrl+⌥+K",
    meetingsDir: "/Users/demo/Library/Application Support/app.nokoe/meetings",
    logsDir: "/Users/demo/Library/Logs/app.nokoe",
    systemLanguage: SYSTEM_LANGUAGE,
    platform: "macos",
  }),
  get_model_status: () => ({
    ready: modelReady,
    diarizationReady: modelReady,
    totalBytes: 672_427_325,
    missingBytes: modelReady ? 0 : 672_427_325,
    dir: "/models",
    downloading: modelDownloading,
  }),
  download_models: async () => {
    modelDownloading = true;
    for (const p of [0.1, 0.35, 0.6, 0.85, 1]) {
      emit("model-download", { file: "parakeet", downloadedBytes: p * 672_427_325, totalBytes: 672_427_325 });
      await new Promise((r) => setTimeout(r, 350));
    }
    SPEECH_MODELS.find((m) => m.id === "parakeet-v3")!.downloaded = true;
    modelReady = true;
    modelDownloading = false;
    emit("model-download-ended", { error: null });
    emit("engine-status", { state: "ready", engineName: "Parakeet TDT v3", error: null });
  },
  get_engine_status: () => ({ state: "ready", engineName: "Parakeet TDT v3", error: null }),
  get_recording_status: () => recording,
  start_recording: () => startSession("meeting"),
  toggle_quick_note: async (): Promise<QuickNoteOutcome> => {
    const session = recording.session;
    if (!session) {
      return { action: "started", meetingId: startSession("note").meetingId };
    }
    if (session.kind === "note") {
      const meta = await handlers.stop_recording({});
      return { action: "saved", meetingId: (meta as { id: string }).id };
    }
    if (!recording.quickNote) {
      const startedAt = new Date().toISOString();
      setRecording({ ...recording, quickNote: { startMs: Date.now() - Date.parse(session.startedAt), startedAt } });
      return { action: "marked", meetingId: null };
    }
    const mark = recording.quickNote;
    setRecording({ ...recording, quickNote: null });
    const id = saveQuickNote(mark.startedAt, Date.now() - Date.parse(mark.startedAt), session.meetingId);
    return { action: "saved", meetingId: id };
  },
  cancel_quick_note: () => {
    if (recording.quickNote) setRecording({ ...recording, quickNote: null });
  },
  stop_recording: async () => {
    timers.forEach((t) => window.clearTimeout(t));
    timers = [];
    const session = recording.session!;
    setRecording({ state: "stopping", session, quickNote: null });
    await new Promise((r) => setTimeout(r, 800));
    setRecording({ state: "idle", session: null, quickNote: null });
    if (session.kind === "note") {
      const id = saveQuickNote(session.startedAt, Date.now() - Date.parse(session.startedAt), null);
      return meetings.get(id)!.meta;
    }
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
      .map((m) => ({
        ...m.meta,
        hasNotes: !!m.notes,
        segmentCount: m.segments.length,
        audioBytes: m.audioBytes,
        preview:
          m.meta.kind === "note"
            ? (m.notes?.split("\n").filter((l) => l.trim() && !l.startsWith("#")).map((l) => l.replace(/^[-*]\s*/, "")).join(" · ") ??
              m.segments.map((s) => s.text).join(" ")).slice(0, 140)
            : null,
      }))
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
  "plugin:dialog|open": ({ options }) =>
    (options as { directory?: boolean }).directory
      ? "/Users/demo/Documents/Obsidian/Reuniones"
      : "/Users/demo/Downloads/Nota de voz.m4a",
  export_meeting: () => "/Users/demo/Documents/Obsidian/Reunión.md",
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
  apply_correction_suggestion: ({ id, wrong }) => {
    const m = meetings.get(id as string)!;
    const correction = (m.meta.correctionSuggestions ?? []).find((c) => c.wrong === wrong);
    if (!correction) return m.meta;
    // The core matches whole words; the mock replaces the text as it is, ignoring case.
    const pattern = new RegExp(correction.wrong.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), "gi");
    for (const s of m.segments) s.text = s.text.replace(pattern, correction.right);
    m.meta.correctionSuggestions = m.meta.correctionSuggestions!.filter((c) => c.wrong !== wrong);
    const rule = `${correction.wrong} = ${correction.right}`;
    settings = { ...settings, corrections: settings.corrections.trim() ? `${settings.corrections.trim()}\n${rule}` : rule };
    // A new object, as the core sends: the window reloads the meeting, and React would skip the same one.
    meetings.set(id as string, { ...m });
    return m.meta;
  },
  dismiss_correction_suggestion: ({ id, wrong }) => {
    const m = meetings.get(id as string)!;
    m.meta.correctionSuggestions = (m.meta.correctionSuggestions ?? []).filter((c) => c.wrong !== wrong);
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
    if (m.meta.kind === "note") {
      m.notes = messages().quickNoteResult.notes;
      emit("notes-status", { meetingId: id, status: "ready", error: null });
      return m.notes;
    }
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
    // And a correction for the transcript (#4), while it still says it that way.
    const correction = SAMPLE.correction;
    m.meta.correctionSuggestions = m.segments.some((s) => s.text.toLowerCase().includes(correction.wrong.toLowerCase()))
      ? [{ ...correction }]
      : [];
    emit("notes-status", { meetingId: id, status: "ready", error: null });
    return NOTES;
  },
  open_meeting_folder: () => undefined,
  open_meetings_folder: () => undefined,
  open_logs_folder: () => undefined,
  get_feedback_info: () => ({
    system: "Mac OS 15.2.0 (aarch64)",
    setup: "Transcription model: parakeet-v3\nTranscription language: automatic\nAI notes: claude-cli\nVoice separation: on\nMeeting detection: off",
    log: [
      "[2026-12-06][09:58:12][nokoe_lib::state][INFO] Engine ready: Parakeet TDT v3",
      "[2026-12-06][10:00:03][nokoe_lib::session][INFO] Recording started",
      "[2026-12-06][10:23:41][nokoe_lib::state][WARN] Could not export meeting 2026-12-06_100003: ~/Documents/Notes is not writable",
    ].join("\n"),
  }),
  list_speech_models: () => SPEECH_MODELS,
  download_speech_model: async ({ id }) => {
    modelDownloading = true;
    // About 5 s: time to leave the setup ("Skip setup") while it runs.
    for (const p of [0.1, 0.35, 0.6, 0.85, 1]) {
      emit("model-download", { file: "whisper", downloadedBytes: p * 574_041_195, totalBytes: 574_041_195 });
      await new Promise((r) => setTimeout(r, 1000));
    }
    SPEECH_MODELS.find((m) => m.id === id)!.downloaded = true;
    modelReady = true;
    modelDownloading = false;
    emit("model-download-ended", { error: null });
    emit("engine-status", { state: "ready", engineName: "Parakeet TDT v3", error: null });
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
    meetings.set(id, structuredClone(IMPORT_TEMPLATE));
    const m = meetings.get(id)!;
    m.meta = { ...m.meta, id, title: messages().importedTitle(file), speakerNames: {}, speakerSuggestions: {}, correctionSuggestions: [] };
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
    meetings.set(id, structuredClone(IMPORT_TEMPLATE));
    const m = meetings.get(id)!;
    m.meta = { ...m.meta, id, title: messages().urlTitle, sourceUrl: address, speakerNames: {}, speakerSuggestions: {}, correctionSuggestions: [] };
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
  list_meeting_apps: () => MEETING_APPS,
  list_microphones: () => [
    { name: "MacBook Pro Microphone", isDefault: true },
    { name: "AirPods Pro", isDefault: false },
  ],
  export_subtitles: () => "/Users/demo/Downloads/2026-12-03 Daily del equipo.srt",
  get_detection_panel: () => mockDetectionPanel(),
  detection_action: ({ action }) => {
    console.info(`[mock] detection: ${action as string}`);
    emit("detection-panel", { kind: "hidden" });
  },
  get_secrets_status: () => secrets,
  set_secret: ({ args }) => {
    const { account, value } = args as { account: string; value: string };
    secrets[account] = !!value.trim();
    return { ...secrets };
  },
  list_connectors: () => CONNECTORS,
  test_audio: async () => {
    const id = window.setInterval(() => {
      emit("audio-level", { mic: Math.random() * 0.7, system: Math.random() * 0.2 });
    }, 100);
    await new Promise((r) => setTimeout(r, 3_000));
    window.clearInterval(id);
    return {
      mic: { opened: true, heard: true, error: null },
      system: { opened: true, heard: false, error: null },
    };
  },
  open_privacy_settings: ({ pane }) => {
    console.info(`[mock] privacy settings: ${pane as string}`);
  },
  check_notes_provider: async ({ settings: s }) => {
    await new Promise((r) => setTimeout(r, 400));
    return mockCheck(s as Settings);
  },
  get_mcp_setup: () => {
    const command = "/Applications/Nokoe.app/Contents/MacOS/nokoe";
    return {
      command,
      args: ["--mcp"],
      claudeDesktop: JSON.stringify({ mcpServers: { nokoe: { command, args: ["--mcp"] } } }, null, 2),
      claudeCode: `claude mcp add --scope user nokoe -- ${command} --mcp`,
      codex: `codex mcp add nokoe -- ${command} --mcp`,
      gemini: `gemini mcp add --scope user nokoe ${command} -- --mcp`,
      windows: false,
      temporary: false,
    };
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

console.info("Nokoe: using the simulated core (src/dev/mockCore.ts)");
