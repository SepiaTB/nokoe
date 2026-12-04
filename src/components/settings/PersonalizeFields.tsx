import { ChipsInput, splitItems } from "../ChipsInput";

/** Vocabulario como etiquetas. Se guarda separado por comas, como lo lee el núcleo
 * (`vocabulary_terms` en `notes/prompts.rs`). */
export function VocabularyField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <ChipsInput
      id="vocabulario"
      label="Vocabulario"
      values={splitItems(value)}
      onChange={(terms) => onChange(terms.join(", "))}
      placeholder="Ana López, Parakeet, Tauri…"
      help="Nombres de personas, proyectos o productos que suelen salir. La transcripción se equivoca sobre todo con ellos, y la IA los corrige al redactar las notas."
    />
  );
}

/** Nombre de quien usa la app, para que las notas no digan «Yo». */
export function UserNameField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <label className="field">
      <span className="field-label">Tu nombre</span>
      <input value={value} onChange={(e) => onChange(e.target.value)} placeholder="Por ejemplo: Laura" />
      <span className="help">Para que las notas digan tu nombre en lugar de «Yo».</span>
    </label>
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
