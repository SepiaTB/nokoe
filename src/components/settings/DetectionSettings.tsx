import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import { catalogText } from "../../i18n";
import type { MeetingAppInfo, Settings } from "../../types";
import { Switch } from "../Switch";
import { SettingRow, SettingsSection } from "./SettingRow";

/**
 * Meeting detection (D64): offer to record when a ticked app opens the microphone,
 * and stop when the call ends. Hidden where the core lists no apps (outside macOS).
 */
export function DetectionSettings({
  settings,
  onUpdate,
}: {
  settings: Settings;
  onUpdate: (patch: Partial<Settings>) => void;
}) {
  const { t } = useTranslation();
  const [apps, setApps] = useState<MeetingAppInfo[]>([]);

  useEffect(() => {
    api
      .listMeetingApps()
      .then(setApps)
      .catch(() => setApps([]));
  }, []);

  if (apps.length === 0) return null;

  /** Ticks or unticks an app, keeping the catalog's order. */
  function toggleApp(id: string, on: boolean) {
    const chosen = new Set(settings.detectionApps);
    if (on) chosen.add(id);
    else chosen.delete(id);
    onUpdate({ detectionApps: apps.map((a) => a.id).filter((a) => chosen.has(a)) });
  }

  return (
    <SettingsSection title={t("settings.detection.title")}>
      <SettingRow label={t("settings.detection.enabled")} info={t("settings.detection.enabledInfo")}>
        <Switch
          label={t("settings.detection.enabled")}
          checked={settings.meetingDetection}
          onChange={(meetingDetection) => onUpdate({ meetingDetection })}
        />
      </SettingRow>
      {settings.meetingDetection && (
        <SettingRow label={t("settings.detection.apps")} info={t("settings.detection.appsInfo")} stacked>
          <div className="check-list">
            {apps.map((app) => (
              <label key={app.id} className="check">
                <input
                  type="checkbox"
                  checked={settings.detectionApps.includes(app.id)}
                  onChange={(e) => toggleApp(app.id, e.target.checked)}
                />
                {catalogText(`settings.detection.appNames.${app.id}`, app.name)}
              </label>
            ))}
          </div>
          {settings.detectionApps.length === 0 && <p className="help">{t("settings.detection.noApps")}</p>}
        </SettingRow>
      )}
    </SettingsSection>
  );
}
