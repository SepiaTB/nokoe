/**
 * The AI connectors as the core describes them (`list_connectors`), for the simulated
 * core and the tests. Mirrors `CONNECTORS` in `src-tauri/src/notes/providers.rs`:
 * when a connector is added there, add it here.
 */
import type { ConnectorField, ConnectorInfo } from "../types";

const field = (kind: ConnectorField["kind"], extra: Partial<ConnectorField> = {}): ConnectorField => ({
  kind,
  default: "",
  required: false,
  options: [],
  presets: [],
  secretAccount: null,
  ...extra,
});

const connector = (id: string, kind: ConnectorInfo["kind"], fields: ConnectorField[], listsModels: boolean): ConnectorInfo => ({
  id,
  kind,
  nameKey: `connectors.${id}.name`,
  descriptionKey: `connectors.${id}.description`,
  fields,
  listsModels,
});

const LEVELS = ["low", "medium", "high", "xhigh", "max"];

export const CONNECTORS: ConnectorInfo[] = [
  connector(
    "claude-cli",
    "cli",
    [
      field("model", { default: "sonnet", options: ["sonnet", "opus", "haiku"] }),
      field("reasoning", { default: "low", options: LEVELS }),
    ],
    false,
  ),
  connector(
    "codex-cli",
    "cli",
    [field("model"), field("reasoning", { default: "low", options: ["low", "medium", "high", "xhigh"] })],
    false,
  ),
  connector("agy-cli", "cli", [field("model"), field("reasoning", { default: "low", options: LEVELS })], true),
  connector(
    "anthropic",
    "http",
    [
      field("apiKey", { required: true, secretAccount: "anthropic-api-key" }),
      field("model", { default: "claude-opus-5-5", required: true }),
      field("reasoning", { default: "medium", options: ["low", "medium", "high"] }),
    ],
    true,
  ),
  connector(
    "local",
    "http",
    [
      field("baseUrl", {
        default: "http://localhost:11434/v1",
        required: true,
        presets: [
          { label: "Ollama", url: "http://localhost:11434/v1" },
          { label: "LM Studio", url: "http://localhost:1234/v1" },
        ],
      }),
      field("model", { required: true }),
    ],
    true,
  ),
  connector(
    "openai-compatible",
    "http",
    [
      field("baseUrl", {
        default: "https://generativelanguage.googleapis.com/v1beta/openai",
        required: true,
        presets: [
          { label: "Gemini", url: "https://generativelanguage.googleapis.com/v1beta/openai" },
          { label: "OpenRouter", url: "https://openrouter.ai/api/v1" },
          { label: "Groq", url: "https://api.groq.com/openai/v1" },
          { label: "OpenAI", url: "https://api.openai.com/v1" },
        ],
      }),
      field("apiKey", { required: true, secretAccount: "openai-api-key" }),
      field("model", { required: true }),
    ],
    true,
  ),
];
