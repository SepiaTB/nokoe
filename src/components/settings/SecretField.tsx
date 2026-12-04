import { useState } from "react";
import { api } from "../../api";
import type { SecretKind, SecretsStatus } from "../../types";

type Props = {
  kind: SecretKind;
  label: string;
  saved: boolean;
  onChange: (status: SecretsStatus) => void;
};

/** Campo para una API key. Se guarda en el Llavero y nunca se vuelve a mostrar. */
export function SecretField({ kind, label, saved, onChange }: Props) {
  const [value, setValue] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function save(newValue: string) {
    setError(null);
    try {
      onChange(await api.setSecret(kind, newValue));
      setValue("");
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div className="field">
      <label className="field-label" htmlFor={kind}>
        {label}
      </label>
      <div className="row">
        <input
          id={kind}
          type="password"
          placeholder={saved ? "Guardada en el Llavero" : "Pega aquí la clave"}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && value.trim()) save(value);
          }}
          autoComplete="off"
        />
        <button onClick={() => save(value)} disabled={!value.trim()}>
          Guardar
        </button>
        {saved && (
          <button onClick={() => save("")} title="Borrar la clave del Llavero">
            Borrar
          </button>
        )}
      </div>
      {error && <p className="error">{error}</p>}
    </div>
  );
}
