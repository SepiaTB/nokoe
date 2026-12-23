import { useEffect, useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { formatBytes, formatPercent } from "../format";
import { useTauriEvent } from "../hooks";
import type { DownloadProgress, ModelDownloadEndedEvent, ModelStatus, SpeechModelInfo } from "../types";

type Props = {
  status: ModelStatus;
  onDownloaded: () => void;
};

/**
 * The model the card offers instead of Parakeet: the one chosen in Settings, if it is in
 * the catalog, runs here and is not Parakeet. The setup saves its choice before it starts
 * the download (D84), so this is also the model the setup is downloading.
 */
function chosenModel(models: SpeechModelInfo[], speechModel: string): SpeechModelInfo | null {
  const model = models.find((m) => m.id === speechModel);
  return model && model.available && model.engine !== "parakeet" ? model : null;
}

/**
 * Card to download the transcription model the first time: the one chosen in Settings
 * (D40), or Parakeet. It also follows a download it did not start, such as the setup's
 * when the setup ends first (D84).
 */
export function ModelSetup({ status, onDownloaded }: Props) {
  const { t } = useTranslation();
  // `undefined` while the settings and the catalog load; `null` for Parakeet.
  const [model, setModel] = useState<SpeechModelInfo | null | undefined>(undefined);
  // Read once, when the card appears: from then on the download events keep it.
  const [downloading, setDownloading] = useState(status.downloading);
  const [progress, setProgress] = useState<DownloadProgress | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([api.getSettings(), api.listSpeechModels()])
      .then(([settings, models]) => setModel(chosenModel(models, settings.speechModel)))
      // Without them, Parakeet, as the card offered before it knew the choice.
      .catch(() => setModel(null));
  }, []);

  // Any model download: this card's, the setup's or one from Models.
  useTauriEvent<DownloadProgress>(EVENTS.modelDownload, (p) => {
    setDownloading(true);
    setProgress(p);
  });
  useTauriEvent<ModelDownloadEndedEvent>(EVENTS.modelDownloadEnded, (e) => {
    setDownloading(false);
    setProgress(null);
    setError(e.error);
    if (e.error === null) onDownloaded();
  });

  async function download() {
    setError(null);
    setDownloading(true);
    try {
      if (model) await api.downloadSpeechModel(model.id);
      else await api.downloadModels();
    } catch (e) {
      // Also when the core refuses because another download is running: that one's
      // progress events bring the bar back.
      setError(String(e));
      setDownloading(false);
    }
  }

  const percent =
    progress && progress.totalBytes > 0
      ? Math.round((progress.downloadedBytes / progress.totalBytes) * 100)
      : 0;

  if (model === undefined) {
    return (
      <div className="card">
        <h2>{t("modelSetup.title")}</h2>
        <p className="placeholder">{t("common.loading")}</p>
      </div>
    );
  }

  return (
    <div className="card">
      <h2>{t("modelSetup.title")}</h2>
      <p>
        {model ? (
          <Trans
            i18nKey="modelSetup.bodyChosen"
            values={{ name: model.name, size: formatBytes(model.sizeBytes) }}
          />
        ) : (
          <Trans i18nKey="modelSetup.body" values={{ size: formatBytes(status.missingBytes) }} />
        )}
      </p>
      {downloading ? (
        <div className="progress" aria-label={t("modelSetup.progress")}>
          <div className="progress-bar" style={{ width: `${percent}%` }} />
          <span>
            {progress
              ? t("modelSetup.progressText", {
                  done: formatBytes(progress.downloadedBytes),
                  total: formatBytes(progress.totalBytes),
                  percent: formatPercent(percent / 100),
                })
              : t("modelSetup.starting")}
          </span>
        </div>
      ) : (
        <button className="primary" onClick={download}>
          {t("modelSetup.download")}
        </button>
      )}
      {error && <p className="error">{error}</p>}
    </div>
  );
}
