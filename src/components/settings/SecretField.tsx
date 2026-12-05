import { useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import type { SecretKind, SecretsStatus } from "../../types";

type Props = {
  kind: SecretKind;
  label: string;
  saved: boolean;
  onChange: (status: SecretsStatus) => void;
};

/** Field for an API key. It is stored in the Keychain and never shown again. */
export function SecretField({ kind, label, saved, onChange }: Props) {
  const { t } = useTranslation();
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
          placeholder={saved ? t("settings.secret.saved") : t("settings.secret.paste")}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && value.trim()) save(value);
          }}
          autoComplete="off"
        />
        <button onClick={() => save(value)} disabled={!value.trim()}>
          {t("common.save")}
        </button>
        {saved && (
          <button onClick={() => save("")} title={t("settings.secret.deleteTitle")}>
            {t("common.delete")}
          </button>
        )}
      </div>
      {error && <p className="error">{error}</p>}
    </div>
  );
}
