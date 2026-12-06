import { useTranslation } from "react-i18next";
import type { SecretsStatus, Settings } from "../../types";
import { ConnectorSettings } from "../settings/ConnectorSettings";

const LOCAL = "local";
const DEFAULT_SERVICE = "claude-cli";

export function NotesStep({
  settings,
  secrets,
  onUpdate,
  onSecretsChange,
}: {
  settings: Settings;
  secrets: SecretsStatus | null;
  onUpdate: (patch: Partial<Settings>) => void;
  onSecretsChange: (status: SecretsStatus) => void;
}) {
  const { t } = useTranslation();
  const choice = !settings.notesEnabled ? "none" : settings.notesProvider === LOCAL ? "local" : "cloud";

  return (
    <>
      <p className="help">{t("setup.notes.body")}</p>
      <div className="setup-choices" role="radiogroup" aria-label={t("setup.notes.title")}>
        <div className={choice === "none" ? "connector active" : "connector"}>
          <button
            type="button"
            role="radio"
            aria-checked={choice === "none"}
            className="connector-head"
            onClick={() => onUpdate({ notesEnabled: false })}
          >
            <span className="connector-radio" aria-hidden />
            <span className="connector-text">
              <strong>{t("setup.notes.none")}</strong>
              <span>{t("setup.notes.noneInfo")}</span>
            </span>
          </button>
        </div>

        <div className={choice === "local" ? "connector active" : "connector"}>
          <button
            type="button"
            role="radio"
            aria-checked={choice === "local"}
            className="connector-head"
            onClick={() => onUpdate({ notesEnabled: true, notesProvider: LOCAL })}
          >
            <span className="connector-radio" aria-hidden />
            <span className="connector-text">
              <strong>{t("setup.notes.local")}</strong>
              <span>{t("setup.notes.localInfo")}</span>
            </span>
          </button>
        </div>

        <div className={choice === "cloud" ? "connector active" : "connector"}>
          <button
            type="button"
            role="radio"
            aria-checked={choice === "cloud"}
            className="connector-head"
            onClick={() =>
              onUpdate({
                notesEnabled: true,
                notesProvider: settings.notesProvider === LOCAL ? DEFAULT_SERVICE : settings.notesProvider,
              })
            }
          >
            <span className="connector-radio" aria-hidden />
            <span className="connector-text">
              <strong>{t("setup.notes.cloud")}</strong>
              <span>{t("setup.notes.cloudInfo")}</span>
            </span>
          </button>
        </div>
      </div>

      {choice === "local" && (
        <ConnectorSettings
          settings={settings}
          secrets={secrets}
          onUpdate={onUpdate}
          onSecretsChange={onSecretsChange}
          only={(c) => c.id === LOCAL}
        />
      )}

      {choice === "cloud" && (
        <>
          <p className="help">{t("setup.notes.cloudPrivacy")}</p>
          <ConnectorSettings
            settings={settings}
            secrets={secrets}
            onUpdate={onUpdate}
            onSecretsChange={onSecretsChange}
            only={(c) => c.id !== LOCAL}
          />
        </>
      )}
    </>
  );
}
