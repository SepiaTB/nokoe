import { useState } from "react";

/** Términos del vocabulario: separados por comas, punto y coma o saltos de línea, como
 * los lee el núcleo (`vocabulary_terms` en `notes/prompts.rs`). */
export function parseTerms(value: string): string[] {
  const terms: string[] = [];
  for (const raw of value.split(/[,;\n]/)) {
    const term = raw.trim();
    if (term && !terms.some((t) => t.toLowerCase() === term.toLowerCase())) terms.push(term);
  }
  return terms;
}

/** Vocabulario como etiquetas: se escribe un término y Intro (o coma) lo añade. */
export function VocabularyField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const [draft, setDraft] = useState("");
  const terms = parseTerms(value);

  function add(text: string) {
    const next = parseTerms([...terms, ...parseTerms(text)].join(","));
    setDraft("");
    if (next.length !== terms.length) onChange(next.join(", "));
  }

  function remove(term: string) {
    onChange(terms.filter((t) => t !== term).join(", "));
  }

  return (
    <div className="field">
      <label className="field-label" htmlFor="vocabulario">
        Vocabulario
      </label>
      <div className="chips-input">
        {terms.map((t) => (
          <span key={t} className="chip">
            {t}
            <button type="button" aria-label={`Quitar «${t}»`} onClick={() => remove(t)}>
              ×
            </button>
          </span>
        ))}
        <input
          id="vocabulario"
          value={draft}
          placeholder={terms.length ? "Añadir…" : "Ana López, Parakeet, Tauri…"}
          onChange={(e) => {
            const text = e.target.value;
            if (/[,;]/.test(text)) add(text);
            else setDraft(text);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              add(draft);
            } else if (e.key === "Backspace" && !draft && terms.length) {
              remove(terms[terms.length - 1]);
            }
          }}
          onBlur={() => draft.trim() && add(draft)}
        />
      </div>
      <span className="help">
        Nombres de personas, proyectos o productos que suelen salir. La transcripción se equivoca
        sobre todo con ellos, y la IA los corrige al redactar las notas.
      </span>
    </div>
  );
}

const SUGGESTIONS = [
  "Escribe las notas en inglés.",
  "Hazlas más breves: solo resumen y tareas.",
  "Destaca los riesgos y los bloqueos.",
  "Añade una sección de próximos pasos.",
];

/** Instrucciones libres para la IA, con sugerencias que se añaden de un clic. */
export function InstructionsField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const lines = value.split("\n").map((l) => l.trim());
  const pending = SUGGESTIONS.filter((s) => !lines.includes(s));

  function append(text: string) {
    onChange(value.trim() ? `${value.trimEnd()}\n${text}` : text);
  }

  return (
    <div className="field">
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
