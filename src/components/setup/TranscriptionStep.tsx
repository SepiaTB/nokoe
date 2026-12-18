import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { formatBytes, formatPercent, languageName, modelLanguages } from "../../format";
import { catalogText } from "../../i18n";
import type { Settings, SpeechModelInfo } from "../../types";
import { LanguagePicker } from "../LanguagePicker";
import { type DownloadState, recommendedModel } from "./steps";

export function TranscriptionStep({
  settings,
  models,
  download,
  onUpdate,
  onDownload,
}: {
  settings: Settings;
  models: SpeechModelInfo[];
  download: DownloadState | null;
  onUpdate: (patch: Partial<Settings>) => void;
  onDownload: (model: SpeechModelInfo) => void;
}) {
  const { t } = useTranslation();
  const { model, covers } = recommendedModel(models, settings.languages);

  useEffect(() => {
    if (model.downloaded && settings.speechModel !== model.id) {
      onUpdate({ speechModel: model.id });
    }
  }, [model.id, model.downloaded]);

  const missingLanguages = settings.languages
    .filter((l) => !model.languages.includes(l))
    .map(languageName)
    .join(", ");

  const isDownloaded = model.downloaded || (download?.modelId === model.id && download.status === "done");
  const isDownloadingThis = download?.modelId === model.id && download.status === "downloading";
  const isDownloadingOther = download !== null && download.status === "downloading" && download.modelId !== model.id;
  const downloadError = download?.modelId === model.id && download.status === "error" ? download.error : null;

  return (
    <>
      <p className="help">{t("setup.transcription.body")}</p>
      <LanguagePicker
        id="setup-languages"
        label={t("setup.transcription.languages")}
        value={settings.languages}
        options={modelLanguages(models)}
        onChange={(languages) => onUpdate({ languages })}
      />

      <div className="setup-model">
        <strong>{t("setup.transcription.model", { name: model.name })}</strong>
        <p className="help">{catalogText(`speechModels.${model.id}.description`, model.description)}</p>
        {model.cpuOnly && <p className="help">{t("models.cpuOnly")}</p>}
        {!covers && (
          <p className="warning">{t("setup.transcription.notCovered", { languages: missingLanguages })}</p>
        )}

        {isDownloaded ? (
          <p className="help">{t("setup.transcription.downloaded")}</p>
        ) : isDownloadingThis ? (
          <>
            <div className="progress" role="progressbar" aria-valuenow={Math.round(download.fraction * 100)} aria-valuemin={0} aria-valuemax={100}>
              <div className="progress-bar" style={{ width: `${Math.round(download.fraction * 100)}%` }} />
            </div>
            <p className="help">
              {t("setup.transcription.downloading", { percent: formatPercent(download.fraction) })}
            </p>
            <p className="help">{t("setup.transcription.background")}</p>
          </>
        ) : (
          <div className="actions">
            <button
              className="primary"
              disabled={isDownloadingOther}
              onClick={() => onDownload(model)}
            >
              {t("setup.transcription.download", { size: formatBytes(model.sizeBytes) })}
            </button>
          </div>
        )}
        {downloadError && <p className="error">{downloadError}</p>}
      </div>
    </>
  );
}
