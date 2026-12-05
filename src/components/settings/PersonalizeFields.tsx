import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { templateDescription, templateName } from "../../i18n";
import type { TemplateInfo } from "../../types";
import { ChipsInput, splitItems } from "../ChipsInput";
import { SettingRow } from "./SettingRow";

/** Vocabulary as tags. Saved comma-separated, the way the core reads it
 * (`vocabulary_terms` in `notes/prompts.rs`). */
export function VocabularyField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const { t } = useTranslation();
  return (
    <div className="setting-block">
      <ChipsInput
        id="vocabulario"
        label={t("settings.vocabulary.label")}
        values={splitItems(value)}
        onChange={(terms) => onChange(terms.join(", "))}
        placeholder={t("settings.vocabulary.placeholder")}
        help={t("settings.vocabulary.help")}
      />
    </div>
  );
}

/** Default notes template, chosen from the built-in and custom ones. */
export function TemplateField({
  value,
  templates,
  onChange,
}: {
  value: string;
  templates: TemplateInfo[];
  onChange: (value: string) => void;
}) {
  const { t } = useTranslation();
  const current = templates.find((x) => x.id === value);
  if (templates.length === 0) return null;
  const description = current ? templateDescription(current) : "";
  return (
    <SettingRow
      label={t("settings.defaultTemplate.label")}
      htmlFor="plantilla-defecto"
      info={`${description ? `${description}. ` : ""}${t("settings.defaultTemplate.info")}`}
    >
      <select id="plantilla-defecto" value={value} onChange={(e) => onChange(e.target.value)}>
        {templates.map((x) => (
          <option key={x.id} value={x.id}>
            {templateName(x)}
          </option>
        ))}
      </select>
    </SettingRow>
  );
}

/** Name of the person using the app, so the notes don't say "Me". */
export function UserNameField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const { t } = useTranslation();
  return (
    <SettingRow label={t("settings.general.userName")} htmlFor="tu-nombre" info={t("settings.general.userNameInfo")}>
      <input
        id="tu-nombre"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={t("settings.general.userNamePlaceholder")}
      />
    </SettingRow>
  );
}

const SUGGESTIONS = [
  "settings.instructions.suggestionLanguage",
  "settings.instructions.suggestionShorter",
  "settings.instructions.suggestionRisks",
  "settings.instructions.suggestionNextSteps",
] as const;

/** Free-form instructions for the AI, with suggestions you can add in one click. They
 * are added in the app language, as the user would write them. */
export function InstructionsField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const { t } = useTranslation();
  const lines = value.split("\n").map((l) => l.trim());
  const pending = SUGGESTIONS.map((key) => t(key)).filter((s) => !lines.includes(s));

  function append(text: string) {
    onChange(value.trim() ? `${value.trimEnd()}\n${text}` : text);
  }

  return (
    <div className="field setting-block">
      <label className="field-label" htmlFor="instrucciones">
        {t("settings.instructions.label")}
      </label>
      <textarea
        id="instrucciones"
        rows={3}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={t("settings.instructions.placeholder")}
      />
      {pending.length > 0 && (
        <div className="suggestions" aria-label={t("common.suggestions")}>
          {pending.map((s) => (
            <button key={s} type="button" className="suggestion" onClick={() => append(s)}>
              + {s}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

/** Folder each meeting is exported to when its notes are generated (D38). */
export function ExportFolderField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const { t } = useTranslation();
  const [error, setError] = useState<string | null>(null);

  async function choose() {
    setError(null);
    try {
      const folder = await open({ directory: true, multiple: false, defaultPath: value || undefined });
      if (typeof folder === "string") onChange(folder);
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <SettingRow label={t("settings.exportFolder.label")} info={t("settings.exportFolder.info")}>
      <span className={value ? "path" : "help"} title={value || undefined}>
        {value || t("settings.exportFolder.none")}
      </span>
      <button onClick={choose}>{value ? t("settings.exportFolder.change") : t("settings.exportFolder.choose")}</button>
      {value && (
        <button className="link inline" onClick={() => onChange("")}>
          {t("common.remove")}
        </button>
      )}
      {error && <p className="error">{error}</p>}
    </SettingRow>
  );
}
