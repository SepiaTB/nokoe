import { useEffect, useRef, useState } from "react";
import { api } from "../../api";
import type { AppInfo, SecretsStatus, Settings } from "../../types";
import { NotesSettings } from "./NotesSettings";

/** Espera desde el último cambio hasta guardar. */
const SAVE_DELAY_MS = 500;

type SaveState = "idle" | "saving" | "saved" | "error";

type Props = { info: AppInfo | null };

/** Ajustes. Se guardan solos: cada cambio se envía al núcleo tras una pausa corta. */
export function SettingsView({ info }: Props) {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [secrets, setSecrets] = useState<SecretsStatus | null>(null);
  const [saveState, setSaveState] = useState<SaveState>("idle");
  const [error, setError] = useState<string | null>(null);
  const latest = useRef<Settings | null>(null);
  const timer = useRef<number | null>(null);

  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        latest.current = s;
        setSettings(s);
      })
      .catch((e) => setError(String(e)));
    api.getSecretsStatus().then(setSecrets).catch(() => undefined);
    // Al salir de la pestaña, guarda lo que quede pendiente.
    return () => {
      if (timer.current !== null) {
        window.clearTimeout(timer.current);
        if (latest.current) api.saveSettings(latest.current).catch(() => undefined);
      }
    };
  }, []);

  async function save() {
    timer.current = null;
    if (!latest.current) return;
    setSaveState("saving");
    try {
      await api.saveSettings(latest.current);
      setSaveState("saved");
      setError(null);
    } catch (e) {
      setSaveState("error");
      setError(String(e));
    }
  }

  function update(patch: Partial<Settings>) {
    if (!latest.current) return;
    const next = { ...latest.current, ...patch };
    latest.current = next;
    setSettings(next);
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = window.setTimeout(save, SAVE_DELAY_MS);
  }

  if (!settings) {
    return (
      <section className="panel">
        {error ? <p className="error">{error}</p> : <p className="placeholder">Cargando…</p>}
      </section>
    );
  }

  return (
    <section className="panel settings scroll">
      <p className={saveState === "error" ? "error save-state" : "help save-state"} aria-live="polite">
        {saveState === "error"
          ? `No se pudo guardar: ${error}`
          : saveState === "saved"
            ? "Guardado"
            : saveState === "saving"
              ? "Guardando…"
              : "Los cambios se guardan automáticamente."}
      </p>

      <NotesSettings
        settings={settings}
        secrets={secrets}
        onUpdate={update}
        onSecretsChange={setSecrets}
      />

      <div className="card">
        <h2>Transcripción</h2>
        <p className="help">
          Parakeet v3 en local: el audio nunca sale de tu Mac. Detecta el idioma automáticamente entre
          25 idiomas europeos (español, inglés, francés, alemán…).
        </p>
      </div>

      <div className="card">
        <h2>Atajos</h2>
        <ul className="help">
          <li>{info?.toggleShortcut ?? "Ctrl+⌥+N"}: mostrar u ocultar esta ventana</li>
          <li>{info?.recordShortcut ?? "Ctrl+⌥+R"}: empezar o parar la grabación</li>
        </ul>
      </div>

      {info && (
        <div className="card">
          <h2>Datos</h2>
          <p className="help">
            Cada reunión se guarda en su carpeta, con la transcripción, las notas y el audio (mic.wav y
            system.wav), en <code>{info.meetingsDir}</code>.
          </p>
          <button className="link" onClick={() => api.openMeetingsFolder()}>
            Abrir la carpeta de reuniones
          </button>
        </div>
      )}
    </section>
  );
}
