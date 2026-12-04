import { useEffect, useState } from "react";
import { api } from "../../api";
import { formatBytes } from "../../format";
import type { AppInfo, StorageInfo } from "../../types";

const AGES = [7, 30, 90];

/** Tarjeta «Datos»: dónde se guardan las reuniones, cuánto ocupan y liberar audio (D34). */
export function StorageCard({ info }: { info: AppInfo }) {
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
    <div className="card">
      <h2>Datos</h2>
      <p className="help">
        Cada reunión se guarda en su carpeta, con la transcripción, las notas y el audio (mic.wav y system.wav),
        en <code>{info.meetingsDir}</code>.
      </p>
      {storage && (
        <p className="help">
          {storage.meetings} reuniones: {formatBytes(storage.totalBytes)}, de los que {formatBytes(storage.audioBytes)}{" "}
          son audio (unos 220 MB por hora). Modelos: {formatBytes(storage.modelsBytes)}.
        </p>
      )}
      {storage && storage.oldAudioMeetings > 0 && (
        <div className="actions">
          <button className={confirm ? "danger-outline" : undefined} onClick={free}>
            {confirm
              ? `Sí, borrar el audio (${formatBytes(storage.oldAudioBytes)})`
              : `Borrar el audio de ${storage.oldAudioMeetings} reunión${storage.oldAudioMeetings === 1 ? "" : "es"}`}
          </button>
          <label className="check">
            de más de
            <select aria-label="Antigüedad" value={days} onChange={(e) => setDays(Number(e.target.value))}>
              {AGES.map((d) => (
                <option key={d} value={d}>
                  {d} días
                </option>
              ))}
            </select>
          </label>
        </div>
      )}
      {message && <p className="help">{message}</p>}
      <button className="link" onClick={() => api.openMeetingsFolder()}>
        Abrir la carpeta de reuniones
      </button>
    </div>
  );
}
