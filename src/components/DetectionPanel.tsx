import { Mic } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../api";
import { useTauriEvent } from "../hooks";
import { applyLanguage, effectiveLanguage } from "../i18n";
import type { DetectionPanel as Panel } from "../types";

/** The language chosen in Settings, or the system's (D48): the panel is a window of its own. */
function syncLanguage() {
  Promise.all([api.getAppInfo(), api.getSettings()])
    .then(([info, settings]) => applyLanguage(effectiveLanguage(settings.appLanguage, info.systemLanguage)))
    .catch(() => undefined);
}

/**
 * Meeting detection panel (D64), in its own small window under the menu bar icon. It
 * offers to record when a watched app opens the microphone, and counts down to the
 * end of the recording when the call ends. The core shows and hides the window.
 */
export function DetectionPanel() {
  const { t } = useTranslation();
  const [panel, setPanel] = useState<Panel>({ kind: "hidden" });
  const [now, setNow] = useState(() => Date.now());
  // An event is newer than the state asked for on load.
  const heard = useRef(false);

  useEffect(() => {
    api
      .getDetectionPanel()
      .then((p) => {
        if (!heard.current) setPanel(p);
      })
      .catch(() => undefined);
  }, []);
  useTauriEvent<Panel>(EVENTS.detectionPanel, (p) => {
    heard.current = true;
    setPanel(p);
  });

  // In case the language changed since the window was created.
  useEffect(() => {
    if (panel.kind !== "hidden") syncLanguage();
  }, [panel.kind]);

  useEffect(() => {
    if (panel.kind !== "ending") return;
    setNow(Date.now());
    const timer = window.setInterval(() => setNow(Date.now()), 500);
    return () => window.clearInterval(timer);
  }, [panel]);

  function act(action: "record" | "dismiss" | "keep") {
    api.detectionAction(action).catch(() => undefined);
  }

  if (panel.kind === "hidden") return null;

  if (panel.kind === "offer") {
    return (
      <div className="detection-panel" role="dialog" aria-label={t("detection.offer", { app: panel.app })}>
        <span className="detection-icon" aria-hidden>
          <Mic size={18} />
        </span>
        <div className="detection-body">
          <p className="detection-title">{t("detection.offer", { app: panel.app })}</p>
          <div className="detection-actions">
            <button className="primary" onClick={() => act("record")}>
              {t("detection.record")}
            </button>
            <button onClick={() => act("dismiss")}>{t("detection.notNow")}</button>
          </div>
        </div>
      </div>
    );
  }

  const seconds = Math.max(0, Math.ceil((panel.stopAt - now) / 1000));
  return (
    <div className="detection-panel" role="dialog" aria-label={t("detection.ended", { app: panel.app })}>
      <span className="detection-icon ending" aria-hidden>
        <Mic size={18} />
      </span>
      <div className="detection-body">
        <p className="detection-title">{t("detection.ended", { app: panel.app })}</p>
        <p className="detection-detail">{t("detection.stoppingIn", { count: seconds })}</p>
        <div className="detection-actions">
          <button onClick={() => act("keep")}>{t("detection.keepRecording")}</button>
        </div>
      </div>
    </div>
  );
}
