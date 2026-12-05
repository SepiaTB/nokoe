import { Check, Download, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { formatBytes, formatPercent, LANGUAGES, languageName } from "../format";
import { useTauriEvent } from "../hooks";
import { catalogText } from "../i18n";
import type { DownloadProgress, Settings, SpeechModelInfo } from "../types";
import { ChipsInput } from "./ChipsInput";
import { SettingRow, SettingsSection } from "./settings/SettingRow";

/** Languages graded in the catalog; for the rest it shows whether the model knows them or not. */
const GRADED = ["es", "en", "ca"];

/**
 * Transcription models (D40), as in Handy: you pick your languages and the app splits the
 * models into the ones you already have, the ones that fit your languages and the ones
 * missing some of them.
 */
export function ModelsView() {
  const { t } = useTranslation();
  const [models, setModels] = useState<SpeechModelInfo[] | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [downloading, setDownloading] = useState<{ id: string; progress: number } | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  function refresh() {
    api.listSpeechModels().then(setModels).catch((e) => setError(String(e)));
  }

  useEffect(() => {
    refresh();
    api.getSettings().then(setSettings).catch((e) => setError(String(e)));
  }, []);

  useTauriEvent<DownloadProgress>(EVENTS.modelDownload, (p) =>
    setDownloading((d) => (d ? { ...d, progress: p.downloadedBytes / Math.max(p.totalBytes, 1) } : d)),
  );

  async function save(patch: Partial<Settings>) {
    if (!settings) return;
    setError(null);
    try {
      setSettings(await api.saveSettings({ ...settings, ...patch }));
    } catch (e) {
      setError(String(e));
    }
  }

  async function download(id: string) {
    setError(null);
    setDownloading({ id, progress: 0 });
    try {
      await api.downloadSpeechModel(id);
      refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setDownloading(null);
    }
  }

  async function remove(id: string) {
    if (confirmDelete !== id) {
      setConfirmDelete(id);
      window.setTimeout(() => setConfirmDelete((c) => (c === id ? null : c)), 4000);
      return;
    }
    setConfirmDelete(null);
    try {
      await api.deleteSpeechModel(id);
      refresh();
    } catch (e) {
      setError(String(e));
    }
  }

  if (!models || !settings || models.length === 0) {
    return (
      <section className="panel">
        {error ? <p className="error">{error}</p> : <p className="placeholder">{t("common.loading")}</p>}
      </section>
    );
  }

  const mine = settings.languages.length ? settings.languages : ["es"];
  const covers = (m: SpeechModelInfo) => mine.every((l) => m.languages.includes(l));
  const groups: { title: string; list: SpeechModelInfo[] }[] = [
    { title: t("models.onThisMac"), list: models.filter((m) => m.downloaded) },
    { title: t("models.forYourLanguages"), list: models.filter((m) => !m.downloaded && covers(m)) },
    { title: t("models.missingLanguages"), list: models.filter((m) => !m.downloaded && !covers(m)) },
  ];
  const active = models.find((m) => m.id === settings.speechModel) ?? models[0];

  return (
    <section className="panel scroll models">
      <div className="models-header">
        <h2>{t("models.title")}</h2>
        <p className="help">{t("models.intro")}</p>
      </div>

      <SettingsSection title={t("models.yourLanguages")}>
        <div className="setting-block">
          <ChipsInput
            id="idiomas"
            label={t("models.languages")}
            values={mine.map(languageName)}
            onChange={(names) =>
              save({
                languages: names
                  .map((n) => LANGUAGES.find((l) => l.name.toLowerCase() === n.toLowerCase() || l.code === n.toLowerCase())?.code)
                  .filter((c): c is string => !!c),
              })
            }
            placeholder={LANGUAGES.filter((l) => !mine.includes(l.code))
              .map((l) => l.name)
              .slice(0, 3)
              .join(", ")}
            help={t("models.languagesHelp", { list: LANGUAGES.map((l) => l.name).join(", ") })}
          />
        </div>
        {active.engine === "whisper" && (
          <SettingRow
            label={t("models.transcriptionLanguage")}
            htmlFor="idioma-transcripcion"
            info={t("models.transcriptionLanguageInfo")}
          >
            <select
              id="idioma-transcripcion"
              value={settings.transcriptionLanguage}
              onChange={(e) => save({ transcriptionLanguage: e.target.value })}
            >
              <option value="">{t("models.automatic")}</option>
              {LANGUAGES.map((l) => (
                <option key={l.code} value={l.code}>
                  {l.name}
                </option>
              ))}
            </select>
          </SettingRow>
        )}
      </SettingsSection>
      {error && <p className="error">{error}</p>}

      {groups
        .filter((g) => g.list.length > 0)
        .map((g) => (
          <SettingsSection key={g.title} title={g.title}>
            {g.list.map((m) => (
              <div key={m.id} className={m.id === active.id ? "model-row active" : "model-row"}>
                <span className="model-check" aria-hidden>
                  {m.id === active.id ? <Check size={16} /> : null}
                </span>
                <div className="model-info">
                  <div className="model-name">
                    <strong>{m.name}</strong>
                    {m.tag && <span className="model-tag">{catalogText(`speechModels.${m.id}.tag`, m.tag)}</span>}
                  </div>
                  <span className="help">{catalogText(`speechModels.${m.id}.description`, m.description)}</span>
                  {m.cpuOnly && <span className="help">{t("models.cpuOnly")}</span>}
                </div>
                <div className="model-grades">
                  {mine.map((l) => {
                    const grade = GRADED.includes(l)
                      ? (m.grades.find((g) => g.language === l)?.grade ?? "—")
                      : m.languages.includes(l)
                        ? "✓"
                        : "—";
                    return (
                      <span
                        key={l}
                        className={grade === "—" ? "grade none" : "grade"}
                        title={t("models.grade", {
                          language: languageName(l),
                          grade: grade === "—" ? t("models.unknownLanguage") : grade,
                        })}
                      >
                        <small>{l.toUpperCase()}</small>
                        {grade}
                      </span>
                    );
                  })}
                </div>
                <span className="speed" title={t("models.speed", { speed: m.speed })} aria-label={t("models.speed", { speed: m.speed })}>
                  {[1, 2, 3, 4].map((n) => (
                    <i key={n} className={n <= m.speed ? "on" : ""} />
                  ))}
                </span>
                <span className="model-size">{formatBytes(m.sizeBytes)}</span>
                <div className="model-action">
                  {!m.available ? (
                    <span className="help">{t("models.unavailable")}</span>
                  ) : m.id === active.id ? (
                    <span className="help">{t("models.inUse")}</span>
                  ) : m.downloaded ? (
                    <>
                      <button onClick={() => save({ speechModel: m.id })}>{t("models.use")}</button>
                      {m.engine === "whisper" && (
                        <button
                          className={confirmDelete === m.id ? "icon-button danger-outline with-text" : "icon-button"}
                          onClick={() => remove(m.id)}
                          aria-label={
                            confirmDelete === m.id
                              ? t("models.confirmDelete", { name: m.name })
                              : t("models.delete", { name: m.name })
                          }
                          title={t("models.deleteTitle")}
                        >
                          <Trash2 size={15} aria-hidden />
                          {confirmDelete === m.id && <span>{t("common.confirmDelete")}</span>}
                        </button>
                      )}
                    </>
                  ) : downloading?.id === m.id ? (
                    <span className="help">{t("models.downloading", { percent: formatPercent(downloading.progress) })}</span>
                  ) : (
                    <button
                      className="with-icon"
                      onClick={() => download(m.id)}
                      disabled={downloading !== null}
                      aria-label={t("models.downloadName", { name: m.name })}
                    >
                      <Download size={15} aria-hidden />
                      {t("models.download")}
                    </button>
                  )}
                </div>
              </div>
            ))}
          </SettingsSection>
        ))}
    </section>
  );
}
