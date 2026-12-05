import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../../api";
import { formatBytes, formatPercent } from "../../format";
import { useTauriEvent } from "../../hooks";
import type { DownloadProgress, Microphone, ModelStatus, Settings } from "../../types";
import { Switch } from "../Switch";
import { SettingRow, SettingsSection } from "./SettingRow";

type Props = {
  settings: Settings;
  onUpdate: (patch: Partial<Settings>) => void;
};

/** "Transcription" card: engine, echo cancellation and voice separation. */
export function TranscriptionSettings({ settings, onUpdate }: Props) {
  const { t } = useTranslation();
  const [models, setModels] = useState<ModelStatus | null>(null);
  const [modelName, setModelName] = useState<string | null>(null);
  const [progress, setProgress] = useState<DownloadProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [microphones, setMicrophones] = useState<Microphone[]>([]);

  useEffect(() => {
    api.listMicrophones().then(setMicrophones).catch(() => setMicrophones([]));
  }, []);

  useEffect(() => {
    api.getModelStatus().then(setModels).catch(() => undefined);
    api
      .listSpeechModels()
      .then((list) => setModelName(list.find((m) => m.id === settings.speechModel)?.name ?? list[0]?.name ?? null))
      .catch(() => undefined);
  }, [settings.speechModel]);

  useTauriEvent<DownloadProgress>(EVENTS.modelDownload, setProgress);

  async function download() {
    setError(null);
    setProgress({ file: "", downloadedBytes: 0, totalBytes: 1 });
    try {
      await api.downloadModels();
      setModels(await api.getModelStatus());
    } catch (e) {
      setError(String(e));
    } finally {
      setProgress(null);
    }
  }

  return (
    <SettingsSection title={t("settings.transcription.title")}>
      <SettingRow label={t("settings.transcription.model")} info={t("settings.transcription.modelInfo")}>
        <span className="help">{t("settings.transcription.modelValue", { name: modelName ?? "…" })}</span>
      </SettingRow>
      <SettingRow label={t("settings.transcription.microphone")} htmlFor="microfono" info={t("settings.transcription.microphoneInfo")}>
        <select id="microfono" value={settings.microphone} onChange={(e) => onUpdate({ microphone: e.target.value })}>
          <option value="">
            {t("settings.transcription.systemMicrophone", {
              name: microphones.find((m) => m.isDefault)?.name ?? "…",
            })}
          </option>
          {microphones.map((m) => (
            <option key={m.name} value={m.name}>
              {m.name}
            </option>
          ))}
          {settings.microphone && !microphones.some((m) => m.name === settings.microphone) && (
            <option value={settings.microphone}>
              {t("settings.transcription.microphoneNotConnected", { name: settings.microphone })}
            </option>
          )}
        </select>
      </SettingRow>
      <SettingRow label={t("settings.transcription.echo")} info={t("settings.transcription.echoInfo")}>
        <span className="help">{t("settings.transcription.echoValue")}</span>
      </SettingRow>
      <SettingRow label={t("settings.transcription.separate")} info={t("settings.transcription.separateInfo")}>
        <Switch
          label={t("settings.transcription.separate")}
          checked={settings.diarizationEnabled}
          onChange={(diarizationEnabled) => onUpdate({ diarizationEnabled })}
        />
      </SettingRow>

      <SettingRow label={t("settings.transcription.corrections")} htmlFor="correcciones" info={t("settings.transcription.correctionsInfo")} stacked>
        <textarea
          id="correcciones"
          className="mono"
          rows={3}
          value={settings.corrections}
          placeholder={t("settings.transcription.correctionsPlaceholder")}
          onChange={(e) => onUpdate({ corrections: e.target.value })}
        />
      </SettingRow>

      {settings.diarizationEnabled && models && !models.diarizationReady && (
        <SettingRow label={t("settings.transcription.voiceModels")} info={t("settings.transcription.voiceModelsInfo")}>
          {progress ? (
            <span className="help">
              {t("settings.transcription.downloading", {
                percent: formatPercent(progress.downloadedBytes / Math.max(progress.totalBytes, 1)),
              })}
            </span>
          ) : (
            <>
              <span className="help">{t("settings.transcription.onceSize", { size: formatBytes(models.missingBytes) })}</span>
              <button onClick={download}>{t("settings.transcription.downloadVoiceModels")}</button>
            </>
          )}
        </SettingRow>
      )}
      {error && <p className="error row-note">{error}</p>}
    </SettingsSection>
  );
}
