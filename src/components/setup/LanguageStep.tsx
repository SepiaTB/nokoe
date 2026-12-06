import { useTranslation } from "react-i18next";
import type { Settings } from "../../types";
import { AppLanguageField } from "../settings/GeneralSettings";

export function LanguageStep({
  settings,
  systemLanguage,
  onUpdate,
}: {
  settings: Settings;
  systemLanguage: string | null;
  onUpdate: (patch: Partial<Settings>) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      <p className="help">{t("setup.language.body")}</p>
      <div className="settings-card">
        <AppLanguageField
          value={settings.appLanguage}
          systemLanguage={systemLanguage}
          onChange={(appLanguage) => onUpdate({ appLanguage })}
        />
      </div>
    </>
  );
}
