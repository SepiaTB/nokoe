import { Trans, useTranslation } from "react-i18next";
import { api } from "../api";
import icono from "../assets/icon.png";
import type { AppInfo } from "../types";
import { SettingRow, SettingsSection } from "./settings/SettingRow";

/** About: version, folders, shortcuts and credits (D46). */
export function AboutView({ info }: { info: AppInfo | null }) {
  const { t } = useTranslation();
  return (
    <section className="panel scroll about">
      <div className="about-header">
        <img src={icono} alt="" width={56} height={56} />
        <div>
          <h2>meeting-notes</h2>
          <p className="help">{t("about.tagline")}</p>
        </div>
      </div>

      <SettingsSection title={t("about.title")}>
        <SettingRow label={t("about.version")}>
          <code>{info ? `v${info.version}` : "…"}</code>
        </SettingRow>
        <SettingRow label={t("about.transcripts")} info={t("about.transcriptsInfo")}>
          <span className="path" title={info?.meetingsDir}>
            {info?.meetingsDir ?? "…"}
          </span>
          <button onClick={() => api.openMeetingsFolder()}>{t("common.open")}</button>
        </SettingRow>
        <SettingRow label={t("about.logs")} info={t("about.logsInfo")}>
          <span className="path" title={info?.logsDir}>
            {info?.logsDir ?? "…"}
          </span>
          <button onClick={() => api.openLogsFolder()}>{t("common.open")}</button>
        </SettingRow>
      </SettingsSection>

      <SettingsSection title={t("about.shortcuts")}>
        <SettingRow label={t("about.toggleRecording")}>
          <kbd>{info?.recordShortcut ?? "…"}</kbd>
        </SettingRow>
        <SettingRow label={t("about.quickNote")}>
          <kbd>{info?.quickNoteShortcut ?? "…"}</kbd>
        </SettingRow>
        <SettingRow label={t("about.toggleWindow")}>
          <kbd>{info?.toggleShortcut ?? "…"}</kbd>
        </SettingRow>
      </SettingsSection>

      <SettingsSection title={t("about.credits")}>
        <div className="credits">
          <p>
            <Trans i18nKey="about.creditsModels" />
          </p>
          <p>{t("about.creditsBuilt")}</p>
        </div>
      </SettingsSection>
    </section>
  );
}
