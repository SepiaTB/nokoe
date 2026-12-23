import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../../api";
import icono from "../../assets/icon.png";
import { formatPercent } from "../../format";
import { useTauriEvent } from "../../hooks";
import type {
  AppInfo,
  DownloadProgress,
  MeetingAppInfo,
  SecretsStatus,
  Settings,
  SpeechModelInfo,
} from "../../types";
import { DetectionStep } from "./DetectionStep";
import { FeaturesStep } from "./FeaturesStep";
import { LanguageStep } from "./LanguageStep";
import { NotesStep } from "./NotesStep";
import { PermissionsStep } from "./PermissionsStep";
import { type DownloadState, type StepId, setupSteps } from "./steps";
import { TranscriptionStep } from "./TranscriptionStep";

const SAVE_DELAY_MS = 500;

const TITLES: Record<
  StepId,
  | "setup.language.title"
  | "setup.transcription.title"
  | "setup.permissions.title"
  | "setup.notes.title"
  | "setup.detection.title"
> = {
  language: "setup.language.title",
  transcription: "setup.transcription.title",
  permissions: "setup.permissions.title",
  notes: "setup.notes.title",
  detection: "setup.detection.title",
};

/** First-run setup wizard (D84), shown the first time the window opens. It ends with a page on what else Nokoe does (D92). */
export function SetupWizard({ info, onDone }: { info: AppInfo | null; onDone: () => void }) {
  const { t } = useTranslation();
  const [settings, setSettings] = useState<Settings | null>(null);
  const [models, setModels] = useState<SpeechModelInfo[] | null>(null);
  const [meetingApps, setMeetingApps] = useState<MeetingAppInfo[] | null>(null);
  const [secrets, setSecrets] = useState<SecretsStatus | null>(null);
  const [index, setIndex] = useState(0);
  const [download, setDownload] = useState<DownloadState | null>(null);
  const [error, setError] = useState<string | null>(null);

  const latest = useRef<Settings | null>(null);
  const timer = useRef<number | null>(null);

  useEffect(() => {
    Promise.all([
      api.getSettings(),
      api.listSpeechModels(),
      api.listMeetingApps().catch(() => [] as MeetingAppInfo[]),
      api.getSecretsStatus(),
    ])
      .then(([s, m, apps, sec]) => {
        latest.current = s;
        setSettings(s);
        setModels(m);
        setMeetingApps(apps);
        setSecrets(sec);
      })
      .catch((e) => setError(String(e)));

    return () => {
      if (timer.current !== null) {
        window.clearTimeout(timer.current);
        timer.current = null;
        if (latest.current) api.saveSettings(latest.current).catch(() => undefined);
      }
    };
  }, []);

  // Each step opens at its top. In the setup the document scrolls, not the panel: there is
  // no `.app` around it to limit its height.
  useLayoutEffect(() => {
    document.documentElement.scrollTop = 0;
  }, [index]);

  useTauriEvent<DownloadProgress>(EVENTS.modelDownload, (progress) => {
    setDownload((d) =>
      d && d.status === "downloading"
        ? {
            ...d,
            fraction: progress.totalBytes > 0 ? progress.downloadedBytes / progress.totalBytes : 0,
          }
        : d,
    );
  });

  async function save(patch: Partial<Settings> = {}) {
    if (!latest.current) return;
    if (timer.current !== null) {
      window.clearTimeout(timer.current);
      timer.current = null;
    }
    const next = { ...latest.current, ...patch };
    latest.current = next;
    setSettings(next);
    setError(null);
    try {
      const saved = await api.saveSettings(next);
      latest.current = saved;
      setSettings(saved);
    } catch (e) {
      setError(String(e));
      throw e;
    }
  }

  function update(patch: Partial<Settings>) {
    if (!latest.current) return;
    const next = { ...latest.current, ...patch };
    latest.current = next;
    setSettings(next);
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => {
      timer.current = null;
      if (latest.current) {
        api.saveSettings(latest.current).catch((e) => setError(String(e)));
      }
    }, SAVE_DELAY_MS);
  }

  async function startDownload(model: SpeechModelInfo) {
    try {
      await save({ speechModel: model.id });
    } catch {
      return;
    }
    setDownload({ modelId: model.id, fraction: 0, status: "downloading", error: null });
    try {
      if (model.engine === "parakeet") {
        await api.downloadModels();
      } else {
        await api.downloadSpeechModel(model.id);
      }
      setDownload({ modelId: model.id, fraction: 1, status: "done", error: null });
      const refreshed = await api.listSpeechModels().catch(() => null);
      if (refreshed) setModels(refreshed);
    } catch (e) {
      setDownload({ modelId: model.id, fraction: 0, status: "error", error: String(e) });
    }
  }

  async function finish() {
    try {
      await save({ setupDone: true });
      onDone();
    } catch {
      // Stay on the wizard; `save` already placed the error in state.
    }
  }

  if (!info || !settings || !models || !meetingApps) {
    return (
      <section className="panel scroll setup">
        <div className="setup-card">
          {error ? <p className="error">{error}</p> : <p className="placeholder">{t("common.loading")}</p>}
        </div>
      </section>
    );
  }

  const steps = setupSteps(info.platform, meetingApps.length);
  // After the steps, a last page says what else Nokoe does (D92). It asks nothing, so
  // "Step N of M" does not count it.
  const onFeatures = index === steps.length;
  const step: StepId | null = onFeatures ? null : steps[index];
  const isFirst = index === 0;

  return (
    <section className="panel scroll setup">
      <div className="setup-card">
        <div className="setup-header">
          <img src={icono} alt="" width={40} height={40} />
          {!onFeatures && <p className="help">{t("setup.step", { current: index + 1, total: steps.length })}</p>}
          {isFirst && (
            <>
              <h1>{t("setup.title")}</h1>
              <p className="help">{t("setup.intro")}</p>
            </>
          )}
          <h2>{step ? t(TITLES[step]) : t("setup.features.title")}</h2>
        </div>

        {step === "language" && (
          <LanguageStep settings={settings} systemLanguage={info.systemLanguage} onUpdate={update} />
        )}
        {step === "transcription" && (
          <TranscriptionStep
            settings={settings}
            models={models}
            download={download}
            onUpdate={update}
            onDownload={startDownload}
          />
        )}
        {step === "permissions" && <PermissionsStep />}
        {step === "notes" && (
          <NotesStep settings={settings} secrets={secrets} onUpdate={update} onSecretsChange={setSecrets} />
        )}
        {step === "detection" && <DetectionStep settings={settings} onUpdate={update} />}
        {onFeatures && (
          <FeaturesStep
            platform={info.platform}
            quickNoteShortcut={info.quickNoteShortcut}
            detection={meetingApps.length > 0}
          />
        )}

        {step !== "transcription" && download?.status === "downloading" && (
          <p className="help">
            {t("setup.transcription.downloading", { percent: formatPercent(download.fraction) })}
          </p>
        )}
        {error && <p className="error">{error}</p>}

        <footer className="setup-footer">
          <div>
            {!onFeatures && (
              <button className="link" onClick={finish}>
                {t("setup.skipAll")}
              </button>
            )}
          </div>
          <div className="actions">
            <button disabled={isFirst} onClick={() => setIndex((i) => Math.max(0, i - 1))}>
              {t("setup.back")}
            </button>
            {/* The last page's button takes the place of "Next": the second click of a double
                click there, or an Enter still held, would end the setup before the page is seen.
                A key press has detail 0. */}
            {onFeatures ? (
              <button
                className="primary"
                onKeyDown={(e) => e.repeat && e.key === "Enter" && e.preventDefault()}
                onClick={(e) => e.detail <= 1 && finish()}
              >
                {t("setup.finish")}
              </button>
            ) : (
              <button className="primary" onClick={() => setIndex((i) => Math.min(steps.length, i + 1))}>
                {t("setup.next")}
              </button>
            )}
          </div>
        </footer>
      </div>
    </section>
  );
}
