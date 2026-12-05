import { useEffect, useRef, useState } from "react";
import { api } from "../../api";
import type { NotesProvider, ProviderCheck, SecretsStatus, Settings, TemplateInfo } from "../../types";
import { Switch } from "../Switch";
import { ExportFolderField, InstructionsField, TemplateField, VocabularyField } from "./PersonalizeFields";
import { SecretField } from "./SecretField";
import { SettingRow, SettingsSection } from "./SettingRow";
import { TemplatesEditor } from "./TemplatesEditor";

const PROVIDERS: { value: NotesProvider; title: string; subtitle: string }[] = [
  { value: "claude-cli", title: "Claude Code", subtitle: "Con tu sesión de Claude, sin API key" },
  { value: "anthropic", title: "Claude por API", subtitle: "Con tu API key de Anthropic" },
  { value: "local", title: "Modelo local", subtitle: "Ollama o LM Studio: nada sale de tu Mac" },
  { value: "openai-compatible", title: "Otro servicio", subtitle: "Gemini, OpenRouter, Groq u OpenAI" },
];

type Preset = { label: string; url: string };

export const LOCAL_PRESETS: Preset[] = [
  { label: "Ollama", url: "http://localhost:11434/v1" },
  { label: "LM Studio", url: "http://localhost:1234/v1" },
];

/** Services with an OpenAI-compatible API. */
export const CLOUD_PRESETS: Preset[] = [
  { label: "Gemini", url: "https://generativelanguage.googleapis.com/v1beta/openai" },
  { label: "OpenRouter", url: "https://openrouter.ai/api/v1" },
  { label: "Groq", url: "https://api.groq.com/openai/v1" },
  { label: "OpenAI", url: "https://api.openai.com/v1" },
];

/** Fields that change the result of each provider's check. */
function checkKey(s: Settings, secrets: SecretsStatus | null): string {
  const fields = {
    "claude-cli": [],
    anthropic: [s.anthropicModel, secrets?.anthropicApiKey],
    local: [s.localBaseUrl, s.localModel],
    "openai-compatible": [s.openaiBaseUrl, s.openaiModel, secrets?.openaiApiKey],
  }[s.notesProvider];
  return JSON.stringify([s.notesProvider, ...fields]);
}

type Props = {
  settings: Settings;
  secrets: SecretsStatus | null;
  onUpdate: (patch: Partial<Settings>) => void;
  onSecretsChange: (status: SecretsStatus) => void;
};

/** "Notas con IA" (AI notes) card: on/off switch, provider, when to generate them, and customization. */
export function NotesSettings({ settings, secrets, onUpdate, onSecretsChange }: Props) {
  const [check, setCheck] = useState<ProviderCheck | null>(null);
  const [checking, setChecking] = useState(false);
  // Built-in templates (custom ones come from the settings, which may not be saved yet).
  const [builtins, setBuiltins] = useState<TemplateInfo[]>([]);
  useEffect(() => {
    api
      .listTemplates()
      .then((all) => setBuiltins(all.filter((t) => !t.custom)))
      .catch(() => undefined);
  }, []);
  const latest = useRef(settings);
  latest.current = settings;
  const seq = useRef(0);

  async function runCheck() {
    const id = ++seq.current;
    setChecking(true);
    try {
      const result = await api.checkNotesProvider(latest.current);
      if (id === seq.current) setCheck(result);
    } catch (e) {
      if (id === seq.current) setCheck({ status: "error", message: String(e), models: [] });
    } finally {
      if (id === seq.current) setChecking(false);
    }
  }

  // Check only when turning notes on, switching provider or editing its fields (after
  // a pause, so it doesn't fire one request per keystroke).
  const key = settings.notesEnabled ? checkKey(settings, secrets) : null;
  useEffect(() => {
    if (!key) return;
    const t = window.setTimeout(runCheck, 600);
    return () => window.clearTimeout(t);
  }, [key]);

  function chooseProvider(provider: NotesProvider) {
    if (provider === settings.notesProvider) return;
    setCheck(null);
    const patch: Partial<Settings> = { notesProvider: provider };
    if (provider === "openai-compatible" && !settings.openaiBaseUrl.trim()) {
      patch.openaiBaseUrl = CLOUD_PRESETS[0].url;
    }
    onUpdate(patch);
  }

  return (
    <SettingsSection title="Notas con IA">
      <SettingRow label="Generar notas con IA" info="Resumen, decisiones y tareas de cada reunión. Solo se envía el texto de la transcripción, nunca el audio.">
        <Switch
          label="Generar notas con IA"
          checked={settings.notesEnabled}
          onChange={(notesEnabled) => onUpdate({ notesEnabled })}
        />
      </SettingRow>

      {!settings.notesEnabled ? (
        <p className="help row-note">
          Desactivado: solo se guarda la transcripción. Actívalo para elegir con qué IA se generan las
          notas.
        </p>
      ) : (
        <>
          <div className="setting-block">
          <span className="block-title">Proveedor</span>
          <div className="provider-grid" role="radiogroup" aria-label="Proveedor de IA">
            {PROVIDERS.map((p) => (
              <button
                key={p.value}
                type="button"
                role="radio"
                aria-checked={settings.notesProvider === p.value}
                className="provider-card"
                onClick={() => chooseProvider(p.value)}
              >
                <strong>{p.title}</strong>
                <span>{p.subtitle}</span>
              </button>
            ))}
          </div>

          <ProviderFields
            settings={settings}
            secrets={secrets}
            models={check?.models ?? []}
            onUpdate={onUpdate}
            onSecretsChange={onSecretsChange}
          />

          <div className="provider-status" aria-live="polite">
            <span className={`status-chip ${checking ? "checking" : (check?.status ?? "checking")}`}>
              {checking || !check ? "Comprobando…" : check.message}
            </span>
            <button onClick={runCheck} disabled={checking}>
              Probar conexión
            </button>
          </div>
          </div>

          <SettingRow label="Al parar la grabación" info="Genera las notas en cuanto termina la reunión.">
            <Switch
              label="Generar las notas al parar la grabación"
              checked={settings.autoNotes}
              onChange={(autoNotes) => onUpdate({ autoNotes })}
            />
          </SettingRow>
          <SettingRow label="En vivo durante la reunión" info="Unas notas parciales que se actualizan mientras se graba.">
            <span className="inline-field">
              cada
              <input
                className="small"
                type="number"
                min={1}
                max={60}
                aria-label="Minutos entre notas en vivo"
                value={settings.liveNotesIntervalMin}
                onChange={(e) => onUpdate({ liveNotesIntervalMin: Number(e.target.value) })}
                disabled={!settings.liveNotes}
              />
              min
            </span>
            <Switch
              label="Notas en vivo durante la reunión"
              checked={settings.liveNotes}
              onChange={(liveNotes) => onUpdate({ liveNotes })}
            />
          </SettingRow>

          <TemplateField
            value={settings.defaultTemplate}
            templates={[...builtins, ...settings.customTemplates.map((t) => ({ ...t, custom: true }))]}
            onChange={(defaultTemplate) => onUpdate({ defaultTemplate })}
          />
          <TemplatesEditor
            builtins={builtins}
            custom={settings.customTemplates}
            onChange={(customTemplates) =>
              onUpdate({
                customTemplates,
                // If the default template is deleted, fall back to "Automática" (Automatic).
                ...(builtins.some((t) => t.id === settings.defaultTemplate) ||
                customTemplates.some((t) => t.id === settings.defaultTemplate)
                  ? {}
                  : { defaultTemplate: "automatica" }),
              })
            }
          />
          <VocabularyField value={settings.vocabulary} onChange={(vocabulary) => onUpdate({ vocabulary })} />
          <InstructionsField
            value={settings.notesInstructions}
            onChange={(notesInstructions) => onUpdate({ notesInstructions })}
          />
          <ExportFolderField value={settings.exportFolder} onChange={(exportFolder) => onUpdate({ exportFolder })} />
        </>
      )}
    </SettingsSection>
  );
}

/** Fields specific to the chosen provider. */
function ProviderFields({
  settings,
  secrets,
  models,
  onUpdate,
  onSecretsChange,
}: {
  settings: Settings;
  secrets: SecretsStatus | null;
  models: string[];
  onUpdate: (patch: Partial<Settings>) => void;
  onSecretsChange: (status: SecretsStatus) => void;
}) {
  switch (settings.notesProvider) {
    case "claude-cli":
      return (
        <p className="help">
          Ejecuta <code>claude -p</code> con la sesión que tengas iniciada en Claude Code. Solo se
          envía el texto de la transcripción, nunca el audio.
        </p>
      );
    case "anthropic":
      return (
        <>
          <SecretField
            kind="anthropic-api-key"
            label="API key de Anthropic"
            saved={secrets?.anthropicApiKey ?? false}
            onChange={onSecretsChange}
          />
          <ModelField
            value={settings.anthropicModel}
            models={models}
            onChange={(anthropicModel) => onUpdate({ anthropicModel })}
          />
        </>
      );
    case "local":
      return (
        <>
          <ServerField
            presets={LOCAL_PRESETS}
            value={settings.localBaseUrl}
            onChange={(localBaseUrl) => onUpdate({ localBaseUrl, localModel: "" })}
          />
          <ModelField
            value={settings.localModel}
            models={models}
            onChange={(localModel) => onUpdate({ localModel })}
          />
        </>
      );
    case "openai-compatible":
      return (
        <>
          <ServerField
            presets={CLOUD_PRESETS}
            value={settings.openaiBaseUrl}
            onChange={(openaiBaseUrl) => onUpdate({ openaiBaseUrl, openaiModel: "" })}
          />
          <SecretField
            kind="openai-api-key"
            label="API key del servicio"
            saved={secrets?.openaiApiKey ?? false}
            onChange={onSecretsChange}
          />
          <ModelField
            value={settings.openaiModel}
            models={models}
            onChange={(openaiModel) => onUpdate({ openaiModel })}
          />
        </>
      );
  }
}

/** Server: shortcuts to well-known servers plus the editable URL. */
function ServerField({
  presets,
  value,
  onChange,
}: {
  presets: Preset[];
  value: string;
  onChange: (url: string) => void;
}) {
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  const active = presets.find((p) => p.url === value.trim().replace(/\/+$/, ""));

  return (
    <div className="field">
      <span className="field-label">Servidor</span>
      <div className="segmented" role="group" aria-label="Servidores conocidos">
        {presets.map((p) => (
          <button key={p.label} type="button" aria-pressed={active === p} onClick={() => onChange(p.url)}>
            {p.label}
          </button>
        ))}
        <button type="button" aria-pressed={!active} onClick={() => onChange("")}>
          Otro
        </button>
      </div>
      <input
        aria-label="URL del servidor"
        value={draft}
        placeholder="https://…/v1"
        onChange={(e) => setDraft(e.target.value)}
        onBlur={() => draft !== value && onChange(draft)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && draft !== value) onChange(draft);
        }}
      />
    </div>
  );
}

/** Model: a dropdown if the provider returned its models; otherwise a text field. */
function ModelField({
  value,
  models,
  onChange,
}: {
  value: string;
  models: string[];
  onChange: (model: string) => void;
}) {
  return (
    <label className="field">
      <span className="field-label">Modelo</span>
      {models.length > 0 ? (
        <select value={value} onChange={(e) => onChange(e.target.value)}>
          {!value && <option value="">Elige un modelo…</option>}
          {value && !models.includes(value) && <option value={value}>{value} (no disponible)</option>}
          {models.map((m) => (
            <option key={m} value={m}>
              {m}
            </option>
          ))}
        </select>
      ) : (
        <input value={value} onChange={(e) => onChange(e.target.value)} placeholder="Nombre del modelo" />
      )}
    </label>
  );
}
