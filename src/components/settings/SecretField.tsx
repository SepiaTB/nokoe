import { useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import type { SecretsStatus } from "../../types";

type Props = {
  /** Keychain account, from the connector's API key field. */
  account: string;
  label: string;
  saved: boolean;
  onChange: (status: SecretsStatus) => void;
};

/** Field for an API key. It is stored in the Keychain and never shown again. */
export function SecretField({ account, label, saved, onChange }: Props) {
  const { t } = useTranslation();
  const [value, setValue] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function save(newValue: string) {
    setError(null);
    try {
      onChange(await api.setSecret(account, newValue));
      setValue("");
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div className="field">
      <label className="field-label" htmlFor={account}>
        {label}
      </label>
      <div className="row">
        <input
          id={account}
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
