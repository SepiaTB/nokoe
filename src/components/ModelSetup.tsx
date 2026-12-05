import { useState } from "react";
import { Trans, useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { formatBytes, formatPercent } from "../format";
import { useTauriEvent } from "../hooks";
import type { DownloadProgress, ModelStatus } from "../types";

type Props = {
  status: ModelStatus;
  onDownloaded: () => void;
};

/** Card to download the transcription model the first time. */
export function ModelSetup({ status, onDownloaded }: Props) {
  const { t } = useTranslation();
  const [downloading, setDownloading] = useState(false);
  const [progress, setProgress] = useState<DownloadProgress | null>(null);
  const [error, setError] = useState<string | null>(null);

  useTauriEvent<DownloadProgress>(EVENTS.modelDownload, (p) => {
    setDownloading(true);
    setProgress(p);
  });

  async function download() {
    setError(null);
    setDownloading(true);
    try {
      await api.downloadModels();
      onDownloaded();
    } catch (e) {
      setError(String(e));
    } finally {
      setDownloading(false);
    }
  }

  const percent =
    progress && progress.totalBytes > 0
      ? Math.round((progress.downloadedBytes / progress.totalBytes) * 100)
      : 0;

  return (
    <div className="card">
      <h2>{t("modelSetup.title")}</h2>
      <p>
        <Trans i18nKey="modelSetup.body" values={{ size: formatBytes(status.missingBytes) }} />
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
