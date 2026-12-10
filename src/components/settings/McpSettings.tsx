import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "../../api";
import type { McpSetup } from "../../types";
import { SettingRow, SettingsSection } from "./SettingRow";

/** How long a copy button says "Copied". */
const COPIED_MS = 1_500;

/** Settings → "Connect your AI" (D85): what each AI app needs to start `nokoe --mcp`. */
export function McpSettings() {
  const { t } = useTranslation();
  const [setup, setSetup] = useState<McpSetup | null>(null);
  // The row whose text was copied last, while it says "Copied".
  const [copied, setCopied] = useState<string | null>(null);

  useEffect(() => {
    // If the core cannot say (no program path), the section is not shown.
    api.getMcpSetup().then(setSetup).catch(() => undefined);
  }, []);

  if (!setup) return null;

  async function copy(key: string, text: string) {
    await navigator.clipboard.writeText(text);
    setCopied(key);
    window.setTimeout(() => setCopied((current) => (current === key ? null : current)), COPIED_MS);
  }

  const terminalInfo = setup.windows ? t("settings.mcp.terminalInfoWindows") : t("settings.mcp.terminalInfo");
  const rows = [
    { key: "claudeDesktop", name: t("settings.mcp.claudeDesktop"), info: t("settings.mcp.claudeDesktopInfo"), text: setup.claudeDesktop },
    { key: "claudeCode", name: t("settings.mcp.claudeCode"), info: terminalInfo, text: setup.claudeCode },
    { key: "codex", name: t("settings.mcp.codex"), info: terminalInfo, text: setup.codex },
    { key: "gemini", name: t("settings.mcp.gemini"), info: terminalInfo, text: setup.gemini },
  ];

  return (
    <SettingsSection title={t("settings.mcp.title")}>
      <p className="help row-note">{t("settings.mcp.intro")}</p>
      <p className="help row-note">{t("settings.mcp.privacy")}</p>
      {setup.temporary && <p className="warning row-note">{t("settings.mcp.temporary")}</p>}
      {rows.map(({ key, name, info, text }) => (
        <SettingRow key={key} label={name} stacked>
          <p className="help snippet-note">{info}</p>
          <pre className="snippet">
            <code>{text}</code>
          </pre>
          <button onClick={() => copy(key, text)} aria-label={t("settings.mcp.copyLabel", { name })}>
            {copied === key ? t("settings.mcp.copied") : t("settings.mcp.copy")}
          </button>
        </SettingRow>
      ))}
      <SettingRow label={t("settings.mcp.other")} stacked>
        <p className="help snippet-note">{t("settings.mcp.otherInfo")}</p>
        <code className="path" title={setup.command}>
          {setup.command}
        </code>
      </SettingRow>
    </SettingsSection>
  );
}
