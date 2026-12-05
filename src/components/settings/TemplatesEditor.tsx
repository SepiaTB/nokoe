import { useState } from "react";
import { useTranslation } from "react-i18next";
import { templateDescription, templateName } from "../../i18n";
import type { CustomTemplate, TemplateInfo } from "../../types";

type Props = {
  /** Built-in templates, used as a starting point for a custom one. */
  builtins: TemplateInfo[];
  custom: CustomTemplate[];
  onChange: (custom: CustomTemplate[]) => void;
};

/** Custom templates (D37): created by duplicating a built-in one and edited here. */
export function TemplatesEditor({ builtins, custom, onChange }: Props) {
  const { t } = useTranslation();
  const sources = builtins.filter((t) => t.structure.trim());
  const [source, setSource] = useState("");
  const [editing, setEditing] = useState<CustomTemplate | null>(null);
  const from = source || sources[0]?.id || "";

  function create() {
    const base = sources.find((x) => x.id === from);
    if (!base) return;
    setEditing({
      id: `propia-${Date.now().toString(36)}`,
      name: t("settings.templates.copyName", { name: templateName(base) }),
      description: templateDescription(base),
      structure: base.structure,
    });
  }

  function save(template: CustomTemplate) {
    const exists = custom.some((x) => x.id === template.id);
    onChange(exists ? custom.map((x) => (x.id === template.id ? template : x)) : [...custom, template]);
    setEditing(null);
  }

  return (
    <div className="field setting-block">
      <span className="field-label">{t("settings.templates.yours")}</span>
      {custom.length === 0 ? (
        <span className="help">{t("settings.templates.none")}</span>
      ) : (
        <ul className="template-list">
          {custom.map((x) => (
            <li key={x.id}>
              <span className="template-name">
                <strong>{x.name}</strong>
                {x.description && <span className="help"> · {x.description}</span>}
              </span>
              <button
                className="link inline"
                onClick={() => setEditing(x)}
                aria-label={t("settings.templates.editLabel", { name: x.name })}
              >
                {t("settings.templates.edit")}
              </button>
              <button
                className="link inline"
                onClick={() => onChange(custom.filter((c) => c.id !== x.id))}
                aria-label={t("settings.templates.deleteLabel", { name: x.name })}
              >
                {t("common.delete")}
              </button>
            </li>
          ))}
        </ul>
      )}

      {editing ? (
        <TemplateForm key={editing.id} initial={editing} onSave={save} onCancel={() => setEditing(null)} />
      ) : (
        sources.length > 0 && (
          <div className="template-create">
            <span>{t("settings.templates.newFrom")}</span>
            <select aria-label={t("settings.templates.source")} value={from} onChange={(e) => setSource(e.target.value)}>
              {sources.map((x) => (
                <option key={x.id} value={x.id}>
                  {templateName(x)}
                </option>
              ))}
            </select>
            <button onClick={create}>{t("settings.templates.create")}</button>
          </div>
        )
      )}
      <span className="help">{t("settings.templates.help")}</span>
    </div>
  );
}

function TemplateForm({
  initial,
  onSave,
  onCancel,
}: {
  initial: CustomTemplate;
  onSave: (template: CustomTemplate) => void;
  onCancel: () => void;
}) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(initial);
  const valid = draft.name.trim() !== "" && draft.structure.trim() !== "";

  return (
    <div className="template-form">
      <label className="field">
        <span className="field-label">{t("settings.templates.name")}</span>
        <input
          aria-label={t("settings.templates.nameLabel")}
          value={draft.name}
          onChange={(e) => setDraft({ ...draft, name: e.target.value })}
        />
      </label>
      <label className="field">
        <span className="field-label">{t("settings.templates.purpose")}</span>
        <input
          aria-label={t("settings.templates.purpose")}
          value={draft.description}
          placeholder={t("settings.templates.purposePlaceholder")}
          onChange={(e) => setDraft({ ...draft, description: e.target.value })}
        />
      </label>
      <label className="field">
        <span className="field-label">{t("settings.templates.structure")}</span>
        <textarea
          aria-label={t("settings.templates.structureLabel")}
          className="mono"
          rows={10}
          value={draft.structure}
          onChange={(e) => setDraft({ ...draft, structure: e.target.value })}
        />
        <span className="help">{t("settings.templates.structureHelp")}</span>
      </label>
      <div className="actions">
        <button
          className="primary"
          disabled={!valid}
          onClick={() =>
            onSave({ ...draft, name: draft.name.trim(), description: draft.description.trim() })
          }
        >
          {t("settings.templates.save")}
        </button>
        <button onClick={onCancel}>{t("common.cancel")}</button>
      </div>
    </div>
  );
}
