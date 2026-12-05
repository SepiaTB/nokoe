import { useState } from "react";
import type { CustomTemplate, TemplateInfo } from "../../types";

type Props = {
  /** Built-in templates, used as a starting point for a custom one. */
  builtins: TemplateInfo[];
  custom: CustomTemplate[];
  onChange: (custom: CustomTemplate[]) => void;
};

/** Custom templates (D37): created by duplicating a built-in one and edited here. */
export function TemplatesEditor({ builtins, custom, onChange }: Props) {
  const sources = builtins.filter((t) => t.structure.trim());
  const [source, setSource] = useState("");
  const [editing, setEditing] = useState<CustomTemplate | null>(null);
  const from = source || sources[0]?.id || "";

  function create() {
    const base = sources.find((t) => t.id === from);
    if (!base) return;
    setEditing({
      id: `propia-${Date.now().toString(36)}`,
      name: `${base.name} (mía)`,
      description: base.description,
      structure: base.structure,
    });
  }

  function save(template: CustomTemplate) {
    const exists = custom.some((t) => t.id === template.id);
    onChange(exists ? custom.map((t) => (t.id === template.id ? template : t)) : [...custom, template]);
    setEditing(null);
  }

  return (
    <div className="field setting-block">
      <span className="field-label">Tus plantillas</span>
      {custom.length === 0 ? (
        <span className="help">Todavía no tienes plantillas propias.</span>
      ) : (
        <ul className="template-list">
          {custom.map((t) => (
            <li key={t.id}>
              <span className="template-name">
                <strong>{t.name}</strong>
                {t.description && <span className="help"> · {t.description}</span>}
              </span>
              <button className="link inline" onClick={() => setEditing(t)} aria-label={`Editar «${t.name}»`}>
                Editar
              </button>
              <button
                className="link inline"
                onClick={() => onChange(custom.filter((c) => c.id !== t.id))}
                aria-label={`Borrar «${t.name}»`}
              >
                Borrar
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
            <span>Nueva a partir de</span>
            <select aria-label="Plantilla de partida" value={from} onChange={(e) => setSource(e.target.value)}>
              {sources.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name}
                </option>
              ))}
            </select>
            <button onClick={create}>Crear</button>
          </div>
        )
      )}
      <span className="help">
        Cambia el nombre y la estructura a tu gusto. Las tuyas aparecen en cada reunión, y «Automática» también las
        tiene en cuenta.
      </span>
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
  const [draft, setDraft] = useState(initial);
  const valid = draft.name.trim() !== "" && draft.structure.trim() !== "";

  return (
    <div className="template-form">
      <label className="field">
        <span className="field-label">Nombre</span>
        <input
          aria-label="Nombre de la plantilla"
          value={draft.name}
          onChange={(e) => setDraft({ ...draft, name: e.target.value })}
        />
      </label>
      <label className="field">
        <span className="field-label">Para qué reuniones</span>
        <input
          aria-label="Para qué reuniones"
          value={draft.description}
          placeholder="Por ejemplo: retrospectivas del sprint"
          onChange={(e) => setDraft({ ...draft, description: e.target.value })}
        />
      </label>
      <label className="field">
        <span className="field-label">Estructura</span>
        <textarea
          aria-label="Estructura de la plantilla"
          className="mono"
          rows={10}
          value={draft.structure}
          onChange={(e) => setDraft({ ...draft, structure: e.target.value })}
        />
        <span className="help">
          Lo que se pide a la IA, en Markdown: las secciones (##) y qué poner en cada una. Empieza con «# &lt;Título…&gt;»
          para que la reunión se titule sola.
        </span>
      </label>
      <div className="actions">
        <button
          className="primary"
          disabled={!valid}
          onClick={() =>
            onSave({ ...draft, name: draft.name.trim(), description: draft.description.trim() })
          }
        >
          Guardar plantilla
        </button>
        <button onClick={onCancel}>Cancelar</button>
      </div>
    </div>
  );
}
