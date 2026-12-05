import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import type { TemplateInfo } from "../../types";
import { ChipsInput, splitItems } from "../ChipsInput";
import { SettingRow } from "./SettingRow";

/** Vocabulary as tags. Saved comma-separated, the way the core reads it
 * (`vocabulary_terms` in `notes/prompts.rs`). */
export function VocabularyField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <div className="setting-block">
    <ChipsInput
      id="vocabulario"
      label="Vocabulario"
      values={splitItems(value)}
      onChange={(terms) => onChange(terms.join(", "))}
      placeholder="Ana López, Parakeet, Tauri…"
      help="Nombres de personas, proyectos o productos que suelen salir. La transcripción se equivoca sobre todo con ellos, y la IA los corrige al redactar las notas."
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
  const current = templates.find((t) => t.id === value);
  if (templates.length === 0) return null;
  return (
    <SettingRow
      label="Plantilla por defecto"
      htmlFor="plantilla-defecto"
      info={`${current ? `${current.description}. ` : ""}Cada reunión puede usar otra al generar sus notas.`}
    >
      <select id="plantilla-defecto" value={value} onChange={(e) => onChange(e.target.value)}>
        {templates.map((t) => (
          <option key={t.id} value={t.id}>
            {t.name}
          </option>
        ))}
      </select>
    </SettingRow>
  );
}

/** Name of the person using the app, so the notes don't say "Yo" (Me). */
export function UserNameField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <SettingRow label="Tu nombre" htmlFor="tu-nombre" info="Para que las notas digan tu nombre en lugar de «Yo».">
      <input id="tu-nombre" value={value} onChange={(e) => onChange(e.target.value)} placeholder="Por ejemplo: Laura" />
    </SettingRow>
  );
}

const SUGGESTIONS = [
  "Escribe las notas en inglés.",
  "Hazlas más breves: solo resumen y tareas.",
  "Destaca los riesgos y los bloqueos.",
  "Añade una sección de próximos pasos.",
];

/** Free-form instructions for the AI, with suggestions you can add in one click. */
export function InstructionsField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const lines = value.split("\n").map((l) => l.trim());
  const pending = SUGGESTIONS.filter((s) => !lines.includes(s));

  function append(text: string) {
    onChange(value.trim() ? `${value.trimEnd()}\n${text}` : text);
  }

  return (
    <div className="field setting-block">
      <label className="field-label" htmlFor="instrucciones">
        Instrucciones para la IA
      </label>
      <textarea
        id="instrucciones"
        rows={3}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder="Cómo quieres las notas: idioma, extensión, en qué fijarse…"
      />
      {pending.length > 0 && (
        <div className="suggestions" aria-label="Sugerencias">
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
    <SettingRow
      label="Exportar a una carpeta"
      info="Cada reunión se guarda ahí en Markdown (por ejemplo, en tu bóveda de Obsidian) al generar sus notas, y se actualiza al regenerarlas o al poner nombre a las voces. Si editas el fichero, se sobrescribe en la siguiente actualización."
    >
      <span className={value ? "path" : "help"} title={value || undefined}>
        {value || "Sin carpeta: solo se exporta a mano"}
      </span>
      <button onClick={choose}>{value ? "Cambiar…" : "Elegir carpeta…"}</button>
      {value && (
        <button className="link inline" onClick={() => onChange("")}>
          Quitar
        </button>
      )}
      {error && <p className="error">{error}</p>}
    </SettingRow>
  );
}
