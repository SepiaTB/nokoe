import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { useEffect, useState } from "react";
import type { Settings } from "../../types";
import { Switch } from "../Switch";
import { UserNameField } from "./PersonalizeFields";
import { SettingRow, SettingsSection } from "./SettingRow";

/** General settings: your name and opening the app at login (D46). */
export function GeneralSettings({
  settings,
  onUpdate,
}: {
  settings: Settings;
  onUpdate: (patch: Partial<Settings>) => void;
}) {
  // Stored by the system (a login agent), not in the app settings.
  const [autostart, setAutostart] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    isEnabled()
      .then(setAutostart)
      .catch(() => setAutostart(false));
  }, []);

  async function toggleAutostart(on: boolean) {
    setError(null);
    try {
      await (on ? enable() : disable());
      setAutostart(await isEnabled());
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <SettingsSection title="General">
      <UserNameField value={settings.userName} onChange={(userName) => onUpdate({ userName })} />
      <SettingRow
        label="Abrir al iniciar sesión"
        info="La app se abre sola al encender el Mac, sin mostrar la ventana: queda en la barra de menús, lista para grabar."
      >
        <Switch
          label="Abrir al iniciar sesión"
          checked={autostart ?? false}
          onChange={toggleAutostart}
        />
      </SettingRow>
      {error && <p className="error row-note">{error}</p>}
    </SettingsSection>
  );
}
