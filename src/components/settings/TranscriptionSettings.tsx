import { useEffect, useState } from "react";
import { api, EVENTS } from "../../api";
import { formatBytes } from "../../format";
import { useTauriEvent } from "../../hooks";
import type { DownloadProgress, ModelStatus, Settings } from "../../types";
import { Switch } from "../Switch";

type Props = {
  settings: Settings;
  onUpdate: (patch: Partial<Settings>) => void;
};

/** Tarjeta «Transcripción»: motor, cancelación de eco y separación de voces. */
export function TranscriptionSettings({ settings, onUpdate }: Props) {
  const [models, setModels] = useState<ModelStatus | null>(null);
  const [progress, setProgress] = useState<DownloadProgress | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.getModelStatus().then(setModels).catch(() => undefined);
  }, []);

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
    <div className="card">
      <h2>Transcripción</h2>
      <p className="help">
        Parakeet v3 en local: el audio nunca sale de tu Mac. Detecta el idioma automáticamente entre 25
        idiomas europeos (español, inglés, francés, alemán…).
      </p>
      <p className="help">
        Sin auriculares, el eco de los altavoces se cancela automáticamente, como en una videollamada: lo
        que dicen los demás no aparece como tuyo.
      </p>

      <div className="card-header">
        <div>
          <span className="field-label">Separar las voces de «Otros»</span>
          <p className="help">
            Al terminar cada reunión, distingue a las personas que hablan por el ordenador («Persona 1»,
            «Persona 2»…). Después les puedes poner nombre en la reunión.
          </p>
        </div>
        <Switch
          label="Separar las voces de «Otros»"
          checked={settings.diarizationEnabled}
          onChange={(diarizationEnabled) => onUpdate({ diarizationEnabled })}
        />
      </div>

      {settings.diarizationEnabled && models && !models.diarizationReady && (
        <div className="actions">
          {progress ? (
            <span className="help">
              Descargando… {Math.round((100 * progress.downloadedBytes) / Math.max(progress.totalBytes, 1))} %
            </span>
          ) : (
            <>
              <button onClick={download}>Descargar los modelos de voces</button>
              <span className="help">{formatBytes(models.missingBytes)}, solo una vez</span>
            </>
          )}
        </div>
      )}
      {error && <p className="error">{error}</p>}
    </div>
  );
}
