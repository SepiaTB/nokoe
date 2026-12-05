import { Info } from "lucide-react";
import type { ReactNode } from "react";

/** Settings group: a small uppercase title and a card with rows (D46). */
export function SettingsSection({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="settings-section" aria-label={title}>
      <h3 className="section-title">{title}</h3>
      <div className="settings-card">{children}</div>
    </section>
  );
}

/**
 * A settings row: name, explanation in an ⓘ and the control on the right. With
 * `stacked`, the control goes below at full width (lists, long texts).
 */
export function SettingRow({
  label,
  info,
  htmlFor,
  stacked = false,
  children,
}: {
  label: ReactNode;
  info?: string;
  htmlFor?: string;
  stacked?: boolean;
  children?: ReactNode;
}) {
  return (
    <div className={stacked ? "setting-row stacked" : "setting-row"}>
      <div className="setting-label">
        {htmlFor ? <label htmlFor={htmlFor}>{label}</label> : <span>{label}</span>}
        {info && <InfoTip text={info} />}
      </div>
      {children !== undefined && <div className="setting-control">{children}</div>}
    </div>
  );
}

/** ⓘ icon that shows the explanation on hover or keyboard focus. */
export function InfoTip({ text }: { text: string }) {
  return (
    <span className="info-tip" tabIndex={0} role="img" aria-label={text} data-tip={text}>
      <Info size={14} aria-hidden />
    </span>
  );
}
