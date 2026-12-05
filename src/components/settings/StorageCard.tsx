import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import { formatBytes } from "../../format";
import type { StorageInfo } from "../../types";
import { SettingRow, SettingsSection } from "./SettingRow";

const AGES = [7, 30, 90];

/** "Data" card: where transcripts are stored, how much space they take, and freeing up audio (D34). */
export function StorageCard() {
  const { t } = useTranslation();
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
      setMessage(t("settings.storage.freed", { size: formatBytes(freed) }));
      refresh();
    } catch (e) {
      setMessage(String(e));
    }
  }

  return (
    <SettingsSection title={t("settings.storage.title")}>
      <SettingRow label={t("settings.storage.transcripts")} info={t("settings.storage.transcriptsInfo")}>
        <span className="help">
          {storage
            ? t("settings.storage.usage", {
                count: storage.meetings,
                total: formatBytes(storage.totalBytes),
                audio: formatBytes(storage.audioBytes),
              })
            : "…"}
        </span>
        <button onClick={() => api.openMeetingsFolder()}>{t("settings.storage.openFolder")}</button>
      </SettingRow>
      <SettingRow label={t("settings.storage.models")}>
        <span className="help">{storage ? formatBytes(storage.modelsBytes) : "…"}</span>
      </SettingRow>
      {storage && storage.oldAudioMeetings > 0 && (
        <SettingRow label={t("settings.storage.free")} info={t("settings.storage.freeInfo")}>
          <select aria-label={t("settings.storage.age")} value={days} onChange={(e) => setDays(Number(e.target.value))}>
            {AGES.map((d) => (
              <option key={d} value={d}>
                {t("settings.storage.olderThan", { days: d })}
              </option>
            ))}
          </select>
          <button className={confirm ? "danger-outline" : undefined} onClick={free}>
            {confirm
              ? t("settings.storage.confirmFree", { size: formatBytes(storage.oldAudioBytes) })
              : t("settings.storage.freeButton", { count: storage.oldAudioMeetings })}
          </button>
        </SettingRow>
      )}
      {message && <p className="help row-note">{message}</p>}
    </SettingsSection>
  );
}
