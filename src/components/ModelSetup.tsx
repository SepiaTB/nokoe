import { useState } from "react";
import { api, EVENTS } from "../api";
import { formatBytes } from "../format";
import { useTauriEvent } from "../hooks";
import type { DownloadProgress, ModelStatus } from "../types";

type Props = {
  status: ModelStatus;
  onDownloaded: () => void;
};

/** Tarjeta para descargar el modelo de transcripción la primera vez. */
export function ModelSetup({ status, onDownloaded }: Props) {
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
      <h2>Modelo de transcripción</h2>
      <p>
        La transcripción se hace en tu Mac con <strong>Parakeet v3</strong> (25 idiomas
        europeos, incluido el español). Hay que descargarlo una vez: unos{" "}
        {formatBytes(status.missingBytes)}.
      </p>
      {downloading ? (
        <div className="progress" aria-label="Progreso de la descarga">
          <div className="progress-bar" style={{ width: `${percent}%` }} />
          <span>
            {progress
              ? `${formatBytes(progress.downloadedBytes)} de ${formatBytes(progress.totalBytes)} (${percent} %)`
              : "Empezando…"}
          </span>
        </div>
      ) : (
        <button className="primary" onClick={download}>
          Descargar modelo
        </button>
      )}
      {error && <p className="error">{error}</p>}
    </div>
  );
}
