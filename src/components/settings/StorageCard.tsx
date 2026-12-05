import { useEffect, useState } from "react";
import { api } from "../../api";
import { formatBytes } from "../../format";
import type { StorageInfo } from "../../types";
import { SettingRow, SettingsSection } from "./SettingRow";

const AGES = [7, 30, 90];

/** "Datos" (Data) card: where meetings are stored, how much space they take, and freeing up audio (D34). */
export function StorageCard() {
  const [days, setDays] = useState(30);
  const [storage, setStorage] = useState<StorageInfo | null>(null);
  const [confirm, setConfirm] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  function refresh() {
    api.getStorage(days).then(setStorage).catch(() => undefined);
  }
  useEffect(refresh, [days]);

  async function free() {
    if (!confirm) {
      setConfirm(true);
      return;
    }
    setConfirm(false);
    try {
      const freed = await api.deleteOldAudio(days);
      setMessage(`Liberados ${formatBytes(freed)}. El audio está en la Papelera; las transcripciones y notas se conservan.`);
      refresh();
    } catch (e) {
      setMessage(String(e));
    }
  }

  return (
    <SettingsSection title="Datos">
      <SettingRow
        label="Reuniones"
        info="Cada reunión se guarda en su carpeta, con la transcripción, las notas y el audio (mic.wav y system.wav). El audio ocupa unos 220 MB por hora."
      >
        <span className="help">
          {storage
            ? `${storage.meetings} ${storage.meetings === 1 ? "reunión" : "reuniones"}: ${formatBytes(storage.totalBytes)}, de los que ${formatBytes(storage.audioBytes)} son audio`
            : "…"}
        </span>
        <button onClick={() => api.openMeetingsFolder()}>Abrir carpeta</button>
      </SettingRow>
      <SettingRow label="Modelos">
        <span className="help">{storage ? formatBytes(storage.modelsBytes) : "…"}</span>
      </SettingRow>
      {storage && storage.oldAudioMeetings > 0 && (
        <SettingRow
          label="Liberar espacio"
          info="Manda a la Papelera el audio de las reuniones antiguas. Las transcripciones y las notas se conservan."
        >
          <select aria-label="Antigüedad" value={days} onChange={(e) => setDays(Number(e.target.value))}>
            {AGES.map((d) => (
              <option key={d} value={d}>
                más de {d} días
              </option>
            ))}
          </select>
          <button className={confirm ? "danger-outline" : undefined} onClick={free}>
            {confirm
              ? `Sí, borrar el audio (${formatBytes(storage.oldAudioBytes)})`
              : `Borrar el audio de ${storage.oldAudioMeetings} reunión${storage.oldAudioMeetings === 1 ? "" : "es"}`}
          </button>
        </SettingRow>
      )}
      {message && <p className="help row-note">{message}</p>}
    </SettingsSection>
  );
}
