import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import type { SecretsStatus, Settings, TemplateInfo } from "../../types";
import { Switch } from "../Switch";
import { ConnectorSettings } from "./ConnectorSettings";
import { ExportFolderField, InstructionsField, TemplateField, VocabularyField } from "./PersonalizeFields";
import { SettingRow, SettingsSection } from "./SettingRow";
import { TemplatesEditor } from "./TemplatesEditor";

type Props = {
  settings: Settings;
  secrets: SecretsStatus | null;
  onUpdate: (patch: Partial<Settings>) => void;
  onSecretsChange: (status: SecretsStatus) => void;
};

/** "AI notes" card: on/off switch, connector, when to generate them, and customization. */
export function NotesSettings({ settings, secrets, onUpdate, onSecretsChange }: Props) {
  const { t, i18n } = useTranslation();
  // Built-in templates (custom ones come from the settings, which may not be saved yet).
  // Their structure comes in the app language, which "New from" copies (D62).
  const [builtins, setBuiltins] = useState<TemplateInfo[]>([]);
  useEffect(() => {
    api
      .listTemplates(i18n.language)
      .then((all) => setBuiltins(all.filter((t) => !t.custom)))
      .catch(() => undefined);
  }, [i18n.language]);

  return (
    <SettingsSection title={t("settings.notes.title")}>
      <SettingRow label={t("settings.notes.generate")} info={t("settings.notes.generateInfo")}>
        <Switch
          label={t("settings.notes.generate")}
          checked={settings.notesEnabled}
          onChange={(notesEnabled) => onUpdate({ notesEnabled })}
        />
      </SettingRow>

      {!settings.notesEnabled ? (
        <p className="help row-note">{t("settings.notes.off")}</p>
      ) : (
        <>
          <div className="setting-block">
            <span className="block-title">{t("settings.notes.provider")}</span>
            <ConnectorSettings
              settings={settings}
              secrets={secrets}
              onUpdate={onUpdate}
              onSecretsChange={onSecretsChange}
            />
          </div>
          <p className="help row-note">{t("settings.notes.privacy")}</p>

          <SettingRow label={t("settings.notes.onStop")} info={t("settings.notes.onStopInfo")}>
            <Switch
              label={t("settings.notes.onStopSwitch")}
              checked={settings.autoNotes}
              onChange={(autoNotes) => onUpdate({ autoNotes })}
            />
          </SettingRow>
          <SettingRow label={t("settings.notes.live")} info={t("settings.notes.liveInfo")}>
            <span className="inline-field">
              {t("settings.notes.every")}
              <input
                className="small"
                type="number"
                min={1}
                max={60}
                aria-label={t("settings.notes.liveInterval")}
                value={settings.liveNotesIntervalMin}
                onChange={(e) => onUpdate({ liveNotesIntervalMin: Number(e.target.value) })}
                disabled={!settings.liveNotes}
              />
              {t("settings.notes.minutes")}
            </span>
            <Switch
              label={t("settings.notes.liveSwitch")}
              checked={settings.liveNotes}
              onChange={(liveNotes) => onUpdate({ liveNotes })}
            />
          </SettingRow>

          <TemplateField
            value={settings.defaultTemplate}
            templates={[...builtins, ...settings.customTemplates.map((t) => ({ ...t, custom: true }))]}
            onChange={(defaultTemplate) => onUpdate({ defaultTemplate })}
          />
          <TemplatesEditor
            builtins={builtins}
            custom={settings.customTemplates}
            onChange={(customTemplates) =>
              onUpdate({
                customTemplates,
                // If the default template is deleted, fall back to "automatica" (Automatic).
                ...(builtins.some((t) => t.id === settings.defaultTemplate) ||
                customTemplates.some((t) => t.id === settings.defaultTemplate)
                  ? {}
                  : { defaultTemplate: "automatica" }),
              })
            }
          />
          <VocabularyField value={settings.vocabulary} onChange={(vocabulary) => onUpdate({ vocabulary })} />
          <InstructionsField
            value={settings.notesInstructions}
            onChange={(notesInstructions) => onUpdate({ notesInstructions })}
          />
          <ExportFolderField value={settings.exportFolder} onChange={(exportFolder) => onUpdate({ exportFolder })} />
        </>
      )}
    </SettingsSection>
  );
}
