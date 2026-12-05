import { useState } from "react";
import { useTranslation } from "react-i18next";

/** Splits text into items (on commas, semicolons or line breaks), without empty items or
 * duplicates (case-insensitive). */
export function splitItems(text: string): string[] {
  const items: string[] = [];
  for (const raw of text.split(/[,;\n]/)) {
    const item = raw.trim();
    if (item && !items.some((t) => t.toLowerCase() === item.toLowerCase())) items.push(item);
  }
  return items;
}

type Props = {
  id: string;
  label: string;
  values: string[];
  onChange: (values: string[]) => void;
  placeholder: string;
  help?: string;
};

/** Editable tag list: Enter or a comma adds, × removes, and Backspace on an empty
 * field removes the last one. */
export function ChipsInput({ id, label, values, onChange, placeholder, help }: Props) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState("");

  function add(text: string) {
    const next = splitItems([...values, ...splitItems(text)].join(","));
    setDraft("");
    if (next.length !== values.length) onChange(next);
  }

  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {label}
      </label>
      <div className="chips-input">
        {values.map((v) => (
          <span key={v} className="chip">
            {v}
            <button type="button" aria-label={t("common.removeItem", { item: v })} onClick={() => onChange(values.filter((x) => x !== v))}>
              ×
            </button>
          </span>
        ))}
        <input
          id={id}
          value={draft}
          placeholder={values.length ? t("common.add") : placeholder}
          onChange={(e) => {
            const text = e.target.value;
            if (/[,;]/.test(text)) add(text);
            else setDraft(text);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              add(draft);
            } else if (e.key === "Backspace" && !draft && values.length) {
              onChange(values.slice(0, -1));
            }
          }}
          onBlur={() => draft.trim() && add(draft)}
        />
      </div>
      {help && <span className="help">{help}</span>}
    </div>
  );
}
