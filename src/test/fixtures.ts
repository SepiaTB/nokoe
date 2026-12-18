/** Sample data for the component tests. */
import type { McpSetup, MeetingDetail, Segment, SessionInfo, Settings } from "../types";

export const settings: Settings = {
  notesEnabled: false,
  notesProvider: "claude-cli",
  connectors: {},
  autoNotes: false,
  liveNotes: false,
  liveNotesIntervalMin: 3,
  notesInstructions: "",
  vocabulary: "",
  userName: "",
  diarizationEnabled: true,
  defaultTemplate: "reunion",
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
  setupDone: true,
  version: 4,
};

export const templates = [
  {
    id: "automatica",
    name: "Automática",
    description: "La IA elige la estructura que encaja con cada reunión",
    structure: "",
    custom: false,
  },
  {
    id: "reunion",
    name: "Reunión",
    description: "Resumen, decisiones y tareas",
    structure: "# <Title>\n\n## Summary",
    custom: false,
  },
  {
    id: "daily",
    name: "Daily o seguimiento",
    description: "Por persona",
    structure: "# <Daily>\n\n## Per person",
    custom: false,
  },
];

export function segment(id: string, text: string, extra: Partial<Segment> = {}): Segment {
  const [channel, n] = id.split("-") as [Segment["channel"], string];
  const startMs = Number(n) * 3_000;
  return { id, channel, startMs, endMs: startMs + 2_500, text, echo: false, ...extra };
}

export const session: SessionInfo = {
  meetingId: "2026-12-03_100000",
  title: "Reunión del 03/12/2026 10:00",
  startedAt: "2026-12-03T10:00:00+01:00",
  sources: [
    { channel: "mic", sampleRate: 48_000, deviceName: "Micrófono del MacBook" },
    { channel: "system", sampleRate: 48_000, deviceName: "Altavoces del MacBook" },
  ],
  warnings: [],
};

/** A quick note (D59): no audio, a short transcript. */
export function quickNote(extra: Partial<MeetingDetail> = {}): MeetingDetail {
  return meeting({
    meta: {
      id: "2026-12-04_090500",
      kind: "note",
      title: "Quick note 2026-12-04 09:05",
      startedAt: "2026-12-04T09:05:00+01:00",
      endedAt: "2026-12-04T09:05:40+01:00",
      durationMs: 40_000,
      participants: [],
      speakerNames: {},
    },
    segments: [
      segment("system-0", "Para escribir un buen prompt, empieza por el rol."),
      segment("system-1", "Después añade dos ejemplos."),
    ],
    audioBytes: 0,
    processing: null,
    dir: "/tmp/reuniones/2026-12-04_090500",
    ...extra,
  });
}

export function meeting(extra: Partial<MeetingDetail> = {}): MeetingDetail {
  return {
    meta: {
      id: "2026-12-03_100000",
      title: "Reunión del 03/12/2026 10:00",
      startedAt: "2026-12-03T10:00:00+01:00",
      endedAt: "2026-12-03T10:23:00+01:00",
      durationMs: 23 * 60_000,
      participants: [],
      speakerNames: {},
    },
    segments: [segment("system-0", "¿Empezamos con el presupuesto?"), segment("mic-1", "Sí, vamos.")],
    notes: null,
    liveNotes: null,
    dir: "/tmp/reuniones/2026-12-03_100000",
    audioBytes: 47_000_000,
    processing: null,
    ...extra,
  };
}

/** What `get_mcp_setup` returns for Nokoe in Applications on a Mac (D85). */
export const mcpSetup: McpSetup = {
  command: "/Applications/Nokoe.app/Contents/MacOS/nokoe",
  args: ["--mcp"],
  claudeDesktop: JSON.stringify(
    { mcpServers: { nokoe: { command: "/Applications/Nokoe.app/Contents/MacOS/nokoe", args: ["--mcp"] } } },
    null,
    2,
  ),
  claudeCode: "claude mcp add --scope user nokoe -- /Applications/Nokoe.app/Contents/MacOS/nokoe --mcp",
  codex: "codex mcp add nokoe -- /Applications/Nokoe.app/Contents/MacOS/nokoe --mcp",
  gemini: "gemini mcp add --scope user nokoe /Applications/Nokoe.app/Contents/MacOS/nokoe -- --mcp",
  windows: false,
  temporary: false,
};
