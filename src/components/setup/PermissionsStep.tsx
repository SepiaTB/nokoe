import { useState } from "react";
import { useTranslation } from "react-i18next";
import { api, EVENTS } from "../../api";
import { speakerLabel } from "../../format";
import { useTauriEvent } from "../../hooks";
import type { AudioCheck, AudioLevelEvent } from "../../types";
import { LevelMeter } from "../LevelMeter";

export function PermissionsStep() {
  const { t } = useTranslation();
  const [testing, setTesting] = useState(false);
  const [levels, setLevels] = useState<AudioLevelEvent>({ mic: 0, system: 0 });
  const [result, setResult] = useState<AudioCheck | null>(null);
  const [error, setError] = useState<string | null>(null);

  useTauriEvent<AudioLevelEvent>(EVENTS.audioLevel, setLevels);

  async function runTest() {
    setTesting(true);
    setError(null);
    setLevels({ mic: 0, system: 0 });
    try {
      const res = await api.testAudio();
      setResult(res);
    } catch (e) {
      setError(String(e));
    } finally {
      setTesting(false);
      setLevels({ mic: 0, system: 0 });
    }
  }

  async function openPane(pane: "microphone" | "systemAudio") {
    setError(null);
    try {
      await api.openPrivacySettings(pane);
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <>
      <p className="help">{t("setup.permissions.body")}</p>
      <div className="actions">
        <button className="primary" disabled={testing} onClick={runTest}>
          {result ? t("setup.permissions.testAgain") : t("setup.permissions.test")}
        </button>
      </div>

      {testing && (
        <>
          <p className="help">{t("setup.permissions.testing")}</p>
          <div className="meters">
            <LevelMeter label={speakerLabel("mic")} level={levels.mic} active />
            <LevelMeter label={speakerLabel("system")} level={levels.system} active />
          </div>
        </>
      )}

      {result && !testing && (
        <div className="setup-permissions-results">
          {!result.mic.opened ? (
            <p className="warning">
              {t("setup.permissions.failed", { source: t("core.microphone"), error: result.mic.error ?? "" })}
            </p>
          ) : result.mic.heard ? (
            <p className="help">✓ {t("setup.permissions.micOk")}</p>
          ) : (
            <>
              <p className="warning">{t("setup.permissions.micSilent")}</p>
              <div className="actions">
                <button onClick={() => openPane("microphone")}>{t("setup.permissions.openMicrophone")}</button>
              </div>
            </>
          )}

          {!result.system.opened ? (
            <p className="warning">
              {t("setup.permissions.failed", { source: t("core.systemAudio"), error: result.system.error ?? "" })}
            </p>
          ) : result.system.heard ? (
            <p className="help">✓ {t("setup.permissions.systemOk")}</p>
          ) : (
            <>
              <p className="warning">{t("setup.permissions.systemSilent")}</p>
              <div className="actions">
                <button onClick={() => openPane("systemAudio")}>{t("setup.permissions.openSystemAudio")}</button>
              </div>
            </>
          )}
        </div>
      )}

      {error && <p className="error">{error}</p>}
    </>
  );
}
