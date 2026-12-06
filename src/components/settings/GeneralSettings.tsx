import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import { APP_LANGUAGES, applyLanguage, effectiveLanguage } from "../../i18n";
import type { Settings } from "../../types";
import { Switch } from "../Switch";
import { UserNameField } from "./PersonalizeFields";
import { SettingRow, SettingsSection } from "./SettingRow";

/** The app language (D48): switches the window right away; the core switches the menu bar menu when it saves. */
export function AppLanguageField({
  value,
  systemLanguage,
  onChange,
}: {
  value: string;
  systemLanguage: string | null;
  onChange: (appLanguage: string) => void;
}) {
  const { t } = useTranslation();

  function chooseLanguage(appLanguage: string) {
    onChange(appLanguage);
    applyLanguage(effectiveLanguage(appLanguage, systemLanguage ?? ""));
  }

  const systemName = APP_LANGUAGES.find((l) => l.code === systemLanguage)?.name ?? "…";

  return (
    <SettingRow label={t("settings.general.appLanguage")} htmlFor="idioma-app" info={t("settings.general.appLanguageInfo")}>
      <select id="idioma-app" value={value} onChange={(e) => chooseLanguage(e.target.value)}>
        <option value="">{t("settings.general.system", { language: systemName })}</option>
        {APP_LANGUAGES.map((l) => (
          <option key={l.code} value={l.code}>
            {l.name}
          </option>
        ))}
      </select>
    </SettingRow>
  );
}

/** General settings: app language, your name and opening the app at login (D46, D48). */
export function GeneralSettings({
  settings,
  onUpdate,
}: {
  settings: Settings;
  onUpdate: (patch: Partial<Settings>) => void;
}) {
  const { t } = useTranslation();
  // Stored by the system (a login agent), not in the app settings.
  const [autostart, setAutostart] = useState<boolean | null>(null);
  const [systemLanguage, setSystemLanguage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    isEnabled()
      .then(setAutostart)
      .catch(() => setAutostart(false));
    api
      .getAppInfo()
      .then((info) => setSystemLanguage(info.systemLanguage))
      .catch(() => undefined);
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
    <SettingsSection title={t("settings.general.title")}>
      <AppLanguageField
        value={settings.appLanguage}
        systemLanguage={systemLanguage}
        onChange={(appLanguage) => onUpdate({ appLanguage })}
      />
      <UserNameField value={settings.userName} onChange={(userName) => onUpdate({ userName })} />
      <SettingRow label={t("settings.general.openAtLogin")} info={t("settings.general.openAtLoginInfo")}>
        <Switch label={t("settings.general.openAtLogin")} checked={autostart ?? false} onChange={toggleAutostart} />
      </SettingRow>
      {error && <p className="error row-note">{error}</p>}
    </SettingsSection>
  );
}
