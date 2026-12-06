import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import { catalogText } from "../../i18n";
import type {
  ConnectorConfig,
  ConnectorField,
  ConnectorInfo,
  FieldKind,
  ProviderCheck,
  SecretsStatus,
  Settings,
} from "../../types";
import { SecretField } from "./SecretField";

const CONFIG_KEY = { baseUrl: "baseUrl", model: "model", reasoning: "reasoning" } as const;

const fieldOf = (c: ConnectorInfo, kind: FieldKind): ConnectorField | undefined =>
  c.fields.find((f) => f.kind === kind);

/** What the user chose in a field, or the connector's default while it is empty. */
function valueOf(settings: Settings, c: ConnectorInfo, kind: "baseUrl" | "model" | "reasoning"): string {
  const saved = settings.connectors[c.id]?.[CONFIG_KEY[kind]]?.trim();
  return saved || fieldOf(c, kind)?.default || "";
}

/** The settings patch that changes one field of a connector. */
function withField(settings: Settings, c: ConnectorInfo, kind: "baseUrl" | "model" | "reasoning", value: string) {
  const config: ConnectorConfig = Object.assign({ baseUrl: "", model: "", reasoning: "" }, settings.connectors[c.id]);
  config[CONFIG_KEY[kind]] = value;
  // The models belong to the server: another server, another list.
  if (kind === "baseUrl") config.model = "";
  return { connectors: { ...settings.connectors, [c.id]: config } };
}

/** What changes the result of a connector's check. */
export function checkKey(settings: Settings, c: ConnectorInfo, secrets: SecretsStatus | null): string {
  const key = fieldOf(c, "apiKey")?.secretAccount;
  return JSON.stringify([
    c.id,
    fieldOf(c, "baseUrl") ? valueOf(settings, c, "baseUrl") : null,
    c.listsModels && fieldOf(c, "model") ? valueOf(settings, c, "model") : null,
    key ? (secrets?.[key] ?? false) : null,
  ]);
}

type Props = {
  settings: Settings;
  secrets: SecretsStatus | null;
  onUpdate: (patch: Partial<Settings>) => void;
  onSecretsChange: (status: SecretsStatus) => void;
  /** Which connectors to list; all if missing (the setup shows the local one or the others, D84). */
  only?: (connector: ConnectorInfo) => boolean;
};

/**
 * The AI connectors (D60): a list grouped by kind and, under the chosen one, its
 * fields, built from what the core says about it. Nothing here is specific to one
 * provider.
 */
export function ConnectorSettings({ settings, secrets, onUpdate, onSecretsChange, only }: Props) {
  const { t, i18n } = useTranslation();
  const [connectors, setConnectors] = useState<ConnectorInfo[]>([]);
  const [check, setCheck] = useState<ProviderCheck | null>(null);
  const [checking, setChecking] = useState(false);
  const latest = useRef(settings);
  latest.current = settings;
  const seq = useRef(0);

  useEffect(() => {
    api
      .listConnectors()
      .then(setConnectors)
      .catch(() => undefined);
  }, []);

  async function runCheck() {
    const id = ++seq.current;
    setChecking(true);
    try {
      const result = await api.checkNotesProvider(latest.current);
      if (id === seq.current) setCheck(result);
    } catch (e) {
      if (id === seq.current) setCheck({ status: "error", message: String(e), models: [] });
    } finally {
      if (id === seq.current) setChecking(false);
    }
  }

  const selected = connectors.find((c) => c.id === settings.notesProvider);

  // Check when the connector is chosen or its fields change (after a pause, so it
  // does not fire one request per keystroke), and when the language changes, so the
  // core's message comes in the new one (it switches when it saves).
  const key = selected ? `${i18n.language}:${checkKey(settings, selected, secrets)}` : null;
  useEffect(() => {
    if (!key) return;
    const timer = window.setTimeout(runCheck, 600);
    return () => window.clearTimeout(timer);
  }, [key]);

  function choose(c: ConnectorInfo) {
    if (c.id === settings.notesProvider) return;
    setCheck(null);
    onUpdate({ notesProvider: c.id });
  }

  const shown = only ? connectors.filter(only) : connectors;
  const groups = (["cli", "http"] as const).map((kind) => ({
    kind,
    items: shown.filter((c) => c.kind === kind),
  }));

  return (
    <div className="connectors" role="radiogroup" aria-label={t("settings.notes.providerGroup")}>
      {groups
        .filter((g) => g.items.length > 0)
        .map((g) => (
          <div className="connector-group" key={g.kind}>
            <div className="connector-group-head">
              <span className="block-title">{t(g.kind === "cli" ? "connectors.groupCli" : "connectors.groupHttp")}</span>
              <span className="help">{t(g.kind === "cli" ? "connectors.groupCliInfo" : "connectors.groupHttpInfo")}</span>
            </div>
            {g.items.map((c) => {
              const active = c.id === settings.notesProvider;
              return (
                <div className={active ? "connector active" : "connector"} key={c.id}>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={active}
                    className="connector-head"
                    onClick={() => choose(c)}
                  >
                    <span className="connector-radio" aria-hidden />
                    <span className="connector-text">
                      <strong>{catalogText(c.nameKey, c.id)}</strong>
                      <span>{catalogText(c.descriptionKey, "")}</span>
                    </span>
                    <span className="connector-badge" aria-hidden>
                      {t(c.kind === "cli" ? "connectors.badgeCli" : "connectors.badgeHttp")}
                    </span>
                  </button>
                  {active && (
                    <ConnectorPanel
                      connector={c}
                      settings={settings}
                      secrets={secrets}
                      models={check?.models ?? []}
                      check={check}
                      checking={checking}
                      onTest={runCheck}
                      onUpdate={onUpdate}
                      onSecretsChange={onSecretsChange}
                    />
                  )}
                </div>
              );
            })}
          </div>
        ))}
    </div>
  );
}

/** The fields of the chosen connector, its test and, for a program, how it runs. */
function ConnectorPanel({
  connector: c,
  settings,
  secrets,
  models,
  check,
  checking,
  onTest,
  onUpdate,
  onSecretsChange,
}: {
  connector: ConnectorInfo;
  settings: Settings;
  secrets: SecretsStatus | null;
  models: string[];
  check: ProviderCheck | null;
  checking: boolean;
  onTest: () => void;
  onUpdate: (patch: Partial<Settings>) => void;
  onSecretsChange: (status: SecretsStatus) => void;
}) {
  const { t } = useTranslation();
  const set = (kind: "baseUrl" | "model" | "reasoning") => (value: string) =>
    onUpdate(withField(settings, c, kind, value));

  return (
    <div className="connector-panel" role="group" aria-label={t("connectors.settings", { name: catalogText(c.nameKey, c.id) })}>
      {c.fields.map((f) => {
        switch (f.kind) {
          case "apiKey":
            return (
              <SecretField
                key={f.kind}
                account={f.secretAccount ?? ""}
                label={t("connectors.fields.apiKey")}
                saved={secrets?.[f.secretAccount ?? ""] ?? false}
                onChange={onSecretsChange}
              />
            );
          case "baseUrl":
            return (
              <ServerField key={f.kind} presets={f.presets} value={valueOf(settings, c, "baseUrl")} onChange={set("baseUrl")} />
            );
          case "model":
            return (
              <ModelField
                key={f.kind}
                spec={f}
                value={valueOf(settings, c, "model")}
                listed={models}
                onChange={set("model")}
              />
            );
          case "reasoning":
            return (
              <ReasoningField key={f.kind} spec={f} value={valueOf(settings, c, "reasoning")} onChange={set("reasoning")} />
            );
        }
      })}

      {c.kind === "cli" && <p className="help">{t("connectors.hardened")}</p>}

      <div className="provider-status" aria-live="polite">
        <span className={`status-chip ${checking || !check ? "checking" : check.status}`}>
          {checking || !check ? t("settings.notes.checking") : check.message}
        </span>
        <button onClick={onTest} disabled={checking}>
          {t("settings.notes.testConnection")}
        </button>
      </div>
    </div>
  );
}

/** Server: shortcuts to well-known servers plus the editable URL. */
function ServerField({
  presets,
  value,
  onChange,
}: {
  presets: { label: string; url: string }[];
  value: string;
  onChange: (url: string) => void;
}) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  const active = presets.find((p) => p.url === value.trim().replace(/\/+$/, ""));

  return (
    <div className="field">
      <span className="field-label">{t("connectors.fields.baseUrl")}</span>
      {presets.length > 0 && (
        <div className="segmented" role="group" aria-label={t("settings.notes.knownServers")}>
          {presets.map((p) => (
            <button key={p.label} type="button" aria-pressed={active === p} onClick={() => onChange(p.url)}>
              {p.label}
            </button>
          ))}
        </div>
      )}
      <input
        aria-label={t("settings.notes.serverUrl")}
        value={draft}
        placeholder="https://…/v1"
        onChange={(e) => setDraft(e.target.value)}
        onBlur={() => draft !== value && onChange(draft)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && draft !== value) onChange(draft);
        }}
      />
    </div>
  );
}

/**
 * Model: a dropdown with the models the connector listed and the ones it suggests,
 * and a way to type another one; a text field when there is nothing to list.
 */
function ModelField({
  spec,
  value,
  listed,
  onChange,
}: {
  spec: ConnectorField;
  value: string;
  listed: string[];
  onChange: (model: string) => void;
}) {
  const { t } = useTranslation();
  const choices = [...new Set([...listed, ...spec.options])];
  const [typing, setTyping] = useState(false);
  const label = t("connectors.fields.model");

  if (choices.length === 0 || typing) {
    return (
      <div className="field">
        <label className="field-label" htmlFor="connector-model">
          {label}
        </label>
        <input
          id="connector-model"
          value={value}
          placeholder={t("settings.notes.modelName")}
          onChange={(e) => onChange(e.target.value)}
        />
        <span className="help">
          {t("connectors.modelHint")}
          {choices.length > 0 && (
            <>
              {" "}
              <button type="button" className="link" onClick={() => setTyping(false)}>
                {t("connectors.backToList")}
              </button>
            </>
          )}
        </span>
      </div>
    );
  }
  const unknown = value && !choices.includes(value);
  return (
    <div className="field">
      <label className="field-label" htmlFor="connector-model">
        {label}
      </label>
      <select
        id="connector-model"
        value={value}
        onChange={(e) => (e.target.value === "__other__" ? setTyping(true) : onChange(e.target.value))}
      >
        {!value && (
          <option value="">{spec.required ? t("settings.notes.chooseModel") : t("connectors.defaultModel")}</option>
        )}
        {unknown && (
          <option value={value}>{listed.length > 0 ? t("settings.notes.unavailable", { model: value }) : value}</option>
        )}
        {choices.map((m) => (
          <option key={m} value={m}>
            {m}
          </option>
        ))}
        {value && !spec.required && <option value="">{t("connectors.defaultModel")}</option>}
        <option value={"__other__"}>{t("connectors.otherModel")}</option>
      </select>
    </div>
  );
}

/** Reasoning level: how much the model thinks before answering. */
function ReasoningField({
  spec,
  value,
  onChange,
}: {
  spec: ConnectorField;
  value: string;
  onChange: (level: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <div className="field">
      <span className="field-label">{t("connectors.fields.reasoning")}</span>
      <div className="segmented" role="group" aria-label={t("connectors.reasoningGroup")}>
        {spec.options.map((level) => (
          <button key={level} type="button" aria-pressed={value === level} onClick={() => onChange(level)}>
            {catalogText(`connectors.reasoning.${level}`, level)}
          </button>
        ))}
      </div>
      <span className="help">{t("connectors.reasoningInfo")}</span>
    </div>
  );
}
