import { useEffect, useState } from "react";
import { api } from "../api";
import type { AppInfo, NotesProvider, SecretKind, SecretsStatus, Settings } from "../types";

const PROVIDERS: { value: NotesProvider; label: string; help: string }[] = [
  {
    value: "none",
    label: "Sin IA (solo transcripción)",
    help: "Las reuniones se transcriben pero no se generan notas.",
  },
  {
    value: "anthropic",
    label: "Claude (API de Anthropic)",
    help: "Usa tu API key de Anthropic. Solo se envía el texto de la transcripción, nunca el audio.",
  },
  {
    value: "claude-cli",
    label: "Claude Code (tu sesión)",
    help: "Ejecuta «claude -p» con la sesión que ya tienes iniciada en Claude Code. Necesita tener Claude Code instalado.",
  },
  {
    value: "openai-compatible",
    label: "Modelo local o compatible con OpenAI",
    help: "Ollama, LM Studio u otro servidor compatible. Con un modelo local, nada sale de tu Mac.",
  },
];

type Props = { info: AppInfo | null };

function SecretField({
  kind,
  label,
  saved,
  onChange,
}: {
  kind: SecretKind;
  label: string;
  saved: boolean;
  onChange: (status: SecretsStatus) => void;
}) {
  const [value, setValue] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function save(newValue: string) {
    setError(null);
    try {
      onChange(await api.setSecret(kind, newValue));
      setValue("");
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div className="field">
      <span className="field-label">{label}</span>
      <div className="row">
        <input
          type="password"
          placeholder={saved ? "Guardada en el Llavero" : "Pega aquí la clave"}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          autoComplete="off"
        />
        <button onClick={() => save(value)} disabled={!value.trim()}>
          Guardar
        </button>
        {saved && (
          <button onClick={() => save("")} title="Borrar la clave del Llavero">
            Borrar
          </button>
        )}
      </div>
      {error && <p className="error">{error}</p>}
    </div>
  );
}

export function SettingsView({ info }: Props) {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [secrets, setSecrets] = useState<SecretsStatus | null>(null);
  const [saved, setSaved] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.getSettings().then(setSettings).catch((e) => setError(String(e)));
    api.getSecretsStatus().then(setSecrets).catch(() => undefined);
  }, []);

  if (!settings) {
    return <section className="panel">{error ? <p className="error">{error}</p> : <p className="placeholder">Cargando…</p>}</section>;
  }

  function update<K extends keyof Settings>(key: K, value: Settings[K]) {
    setSettings((s) => (s ? { ...s, [key]: value } : s));
    setSaved(false);
  }

  async function save() {
    if (!settings) return;
    setError(null);
    try {
      setSettings(await api.saveSettings(settings));
      setSaved(true);
      window.setTimeout(() => setSaved(false), 2000);
    } catch (e) {
      setError(String(e));
    }
  }

  const provider = PROVIDERS.find((p) => p.value === settings.notesProvider);

  return (
    <section className="panel settings scroll">
      <h2>Notas con IA</h2>

      <label className="field">
        <span className="field-label">Proveedor</span>
        <select
          value={settings.notesProvider}
          onChange={(e) => update("notesProvider", e.target.value as NotesProvider)}
        >
          {PROVIDERS.map((p) => (
            <option key={p.value} value={p.value}>
              {p.label}
            </option>
          ))}
        </select>
        {provider && <span className="help">{provider.help}</span>}
      </label>

      {settings.notesProvider === "anthropic" && (
        <>
          <label className="field">
            <span className="field-label">Modelo</span>
            <input
              value={settings.anthropicModel}
              onChange={(e) => update("anthropicModel", e.target.value)}
              placeholder="claude-opus-5-5"
            />
            <span className="help">Por ejemplo claude-opus-5-5, claude-sonnet-5-5 o claude-haiku-5-5.</span>
          </label>
          <SecretField
            kind="anthropic-api-key"
            label="API key de Anthropic"
            saved={secrets?.anthropicApiKey ?? false}
            onChange={setSecrets}
          />
        </>
      )}

      {settings.notesProvider === "openai-compatible" && (
        <>
          <label className="field">
            <span className="field-label">URL del servidor</span>
            <input
              value={settings.openaiBaseUrl}
              onChange={(e) => update("openaiBaseUrl", e.target.value)}
              placeholder="http://localhost:11434/v1"
            />
          </label>
          <label className="field">
            <span className="field-label">Modelo</span>
            <input
              value={settings.openaiModel}
              onChange={(e) => update("openaiModel", e.target.value)}
              placeholder="llama3.1"
            />
          </label>
          <SecretField
            kind="openai-api-key"
            label="API key (opcional)"
            saved={secrets?.openaiApiKey ?? false}
            onChange={setSecrets}
          />
        </>
      )}

      {settings.notesProvider !== "none" && (
        <>
          <label className="check">
            <input
              type="checkbox"
              checked={settings.autoNotes}
              onChange={(e) => update("autoNotes", e.target.checked)}
            />
            Generar las notas automáticamente al parar la grabación
          </label>

          <label className="check">
            <input
              type="checkbox"
              checked={settings.liveNotes}
              onChange={(e) => update("liveNotes", e.target.checked)}
            />
            Notas en vivo durante la reunión, cada
            <input
              className="small"
              type="number"
              min={1}
              max={60}
              value={settings.liveNotesIntervalMin}
              onChange={(e) => update("liveNotesIntervalMin", Number(e.target.value))}
              disabled={!settings.liveNotes}
            />
            min
          </label>

          <label className="field">
            <span className="field-label">Vocabulario (opcional)</span>
            <textarea
              rows={2}
              value={settings.vocabulary}
              onChange={(e) => update("vocabulary", e.target.value)}
              placeholder="Nombres de personas, proyectos o productos que suelen salir: Ana López, Parakeet, Tauri…"
            />
            <span className="help">
              La transcripción automática se equivoca sobre todo con nombres propios. Con esta lista,
              la IA puede corregirlos al redactar las notas.
            </span>
          </label>

          <label className="field">
            <span className="field-label">Instrucciones adicionales (opcional)</span>
            <textarea
              rows={3}
              value={settings.notesInstructions}
              onChange={(e) => update("notesInstructions", e.target.value)}
              placeholder="Por ejemplo: «Escribe las notas en inglés» o «Destaca los riesgos del proyecto»."
            />
          </label>
        </>
      )}

      <div className="actions">
        <button className="primary" onClick={save}>
          Guardar ajustes
        </button>
        {saved && <span className="ok">Guardado</span>}
      </div>
      {error && <p className="error">{error}</p>}

      <h2>Transcripción</h2>
      <p className="help">
        Parakeet v3 en local: el audio nunca sale de tu Mac. Detecta automáticamente el idioma
        entre 25 idiomas europeos (español, inglés, francés, alemán…).
      </p>

      <h2>Atajos</h2>
      <ul className="help">
        <li>{info?.toggleShortcut ?? "Ctrl+⌥+N"}: mostrar u ocultar esta ventana</li>
        <li>{info?.recordShortcut ?? "Ctrl+⌥+R"}: empezar o parar la grabación</li>
      </ul>

      {info && (
        <>
          <h2>Datos</h2>
          <p className="help">
            Las reuniones se guardan en <code>{info.meetingsDir}</code>, cada una en su carpeta con la
            transcripción, las notas y el audio (mic.wav y system.wav).
          </p>
        </>
      )}
    </section>
  );
}
