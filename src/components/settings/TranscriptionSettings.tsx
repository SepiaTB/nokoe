import { useEffect, useState } from "react";
import { api, EVENTS } from "../../api";
import { formatBytes } from "../../format";
import { useTauriEvent } from "../../hooks";
import type { DownloadProgress, ModelStatus, Settings } from "../../types";
import { Switch } from "../Switch";
import { SettingRow, SettingsSection } from "./SettingRow";

type Props = {
  settings: Settings;
  onUpdate: (patch: Partial<Settings>) => void;
};

/** "Transcripción" (Transcription) card: engine, echo cancellation and voice separation. */
export function TranscriptionSettings({ settings, onUpdate }: Props) {
  const [models, setModels] = useState<ModelStatus | null>(null);
  const [modelName, setModelName] = useState<string | null>(null);
  const [progress, setProgress] = useState<DownloadProgress | null>(null);
  const [error, setError] = useState<string | null>(null);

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
    <SettingsSection title="Transcripción">
      <SettingRow
        label="Modelo"
        info="Transcribe en tu Mac: el audio nunca sale de él. Se elige en la sección Modelos, donde también están los de Whisper para catalán y otros idiomas."
      >
        <span className="help">{modelName ?? "…"} · se elige en Modelos</span>
      </SettingRow>
      <SettingRow
        label="Cancelación de eco"
        info="Sin auriculares, el eco de los altavoces se cancela automáticamente, como en una videollamada: lo que dicen los demás no aparece como tuyo."
      >
        <span className="help">Automática</span>
      </SettingRow>
      <SettingRow
        label="Separar las voces de «Otros»"
        info="Al terminar cada reunión, distingue a las personas que hablan por el ordenador («Persona 1», «Persona 2»…). Después les puedes poner nombre en la reunión."
      >
        <Switch
          label="Separar las voces de «Otros»"
          checked={settings.diarizationEnabled}
          onChange={(diarizationEnabled) => onUpdate({ diarizationEnabled })}
        />
      </SettingRow>

      {settings.diarizationEnabled && models && !models.diarizationReady && (
        <SettingRow label="Modelos de voces" info="Hacen falta para separar las voces. Se descargan una sola vez.">
          {progress ? (
            <span className="help">
              Descargando… {Math.round((100 * progress.downloadedBytes) / Math.max(progress.totalBytes, 1))} %
            </span>
          ) : (
            <>
              <span className="help">{formatBytes(models.missingBytes)}, solo una vez</span>
              <button onClick={download}>Descargar los modelos de voces</button>
            </>
          )}
        </SettingRow>
      )}
      {error && <p className="error row-note">{error}</p>}
    </SettingsSection>
  );
}
