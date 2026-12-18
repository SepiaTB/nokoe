import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import type { SecretsStatus, Settings } from "../../types";
import { DetectionSettings } from "./DetectionSettings";
import { GeneralSettings } from "./GeneralSettings";
import { McpSettings } from "./McpSettings";
import { NotesSettings } from "./NotesSettings";
import { StorageCard } from "./StorageCard";
import { TranscriptionSettings } from "./TranscriptionSettings";

/** Delay after the last change before saving. */
const SAVE_DELAY_MS = 500;

type SaveState = "idle" | "saving" | "saved" | "error";


/** Settings. They save automatically: each change is sent to the core after a short pause. */
export function SettingsView() {
  const { t } = useTranslation();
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
    // When leaving the tab, save anything still pending.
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
        {error ? <p className="error">{error}</p> : <p className="placeholder">{t("common.loading")}</p>}
      </section>
    );
  }

  return (
    <section className="panel settings scroll">
      <p className={saveState === "error" ? "error save-state" : "help save-state"} aria-live="polite">
        {saveState === "error"
          ? t("settings.saveError", { error })
          : saveState === "saved"
            ? t("settings.saved")
            : saveState === "saving"
              ? t("settings.saving")
              : t("settings.autosave")}
      </p>

      <GeneralSettings settings={settings} onUpdate={update} />

      <DetectionSettings settings={settings} onUpdate={update} />

      <NotesSettings
        settings={settings}
        secrets={secrets}
        onUpdate={update}
        onSecretsChange={setSecrets}
      />

      <McpSettings />

      <TranscriptionSettings settings={settings} onUpdate={update} />

      <StorageCard />
    </section>
  );
}
