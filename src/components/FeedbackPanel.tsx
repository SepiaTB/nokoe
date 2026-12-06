import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../api";
import { bugReportUrl } from "../feedback";

/** Inline panel in About showing what will be filled in on GitHub's bug form (D83). */
export function FeedbackPanel({ version, onClose }: { version: string; onClose: () => void }) {
  const { t } = useTranslation();
  const [loaded, setLoaded] = useState(false);
  const [appVersion, setAppVersion] = useState(version);
  const [system, setSystem] = useState("");
  const [setup, setSetup] = useState("");
  const [log, setLog] = useState("");
  const [hasLog, setHasLog] = useState(false);
  const [includeLog, setIncludeLog] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    api
      .getFeedbackInfo()
      .then((info) => {
        if (!active) return;
        setSystem(info.system);
        setSetup(info.setup);
        setLog(info.log);
        setHasLog(info.log.trim().length > 0);
        setLoaded(true);
      })
      .catch((e) => {
        if (!active) return;
        setError(String(e));
        setLoaded(true);
      });
    return () => {
      active = false;
    };
  }, []);

  // The app info can arrive after the panel opened: an empty version field takes it.
  useEffect(() => {
    if (version) setAppVersion((current) => current || version);
  }, [version]);

  async function open() {
    const url = bugReportUrl({
      version: appVersion,
      system,
      setup,
      logs: includeLog ? log : "",
    });
    try {
      await openUrl(url);
      onClose();
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div className="feedback-panel" role="group" aria-label={t("feedback.title")}>
      <p className="help">{t("feedback.intro")}</p>
      <label htmlFor="feedback-version">
        {t("feedback.version")}
        <input
          id="feedback-version"
          maxLength={40}
          value={appVersion}
          onChange={(e) => setAppVersion(e.target.value)}
        />
      </label>
      <label htmlFor="feedback-system">
        {t("feedback.system")}
        <input
          id="feedback-system"
          maxLength={200}
          value={system}
          onChange={(e) => setSystem(e.target.value)}
        />
      </label>
      <label htmlFor="feedback-setup">
        {t("feedback.setup")}
        <textarea
          id="feedback-setup"
          rows={5}
          maxLength={1000}
          value={setup}
          onChange={(e) => setSetup(e.target.value)}
        />
      </label>
      {hasLog && (
        <>
          <label htmlFor="feedback-log">
            {t("feedback.log")}
            <textarea
              id="feedback-log"
              className="mono"
              rows={8}
              value={log}
              onChange={(e) => setLog(e.target.value)}
              disabled={!includeLog}
            />
          </label>
          <label className="feedback-check">
            <input
              type="checkbox"
              checked={includeLog}
              onChange={(e) => setIncludeLog(e.target.checked)}
            />{" "}
            {t("feedback.includeLog")}
          </label>
          <p className="help">{t("feedback.logWarning")}</p>
        </>
      )}
      {error && <p className="error">{error}</p>}
      <div className="actions">
        <button className="primary" disabled={!loaded} onClick={open}>
          {t("feedback.open")}
        </button>
        <button onClick={onClose}>{t("common.cancel")}</button>
      </div>
    </div>
  );
}
