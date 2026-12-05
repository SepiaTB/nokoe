import { Info } from "lucide-react";
import type { ReactNode } from "react";

/** Grupo de ajustes: título pequeño en mayúsculas y una tarjeta con filas (D46). */
export function SettingsSection({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="settings-section" aria-label={title}>
      <h3 className="section-title">{title}</h3>
      <div className="settings-card">{children}</div>
    </section>
  );
}

/**
 * Una fila de ajuste: nombre, explicación en un ⓘ y el control a la derecha. Con
 * `stacked`, el control va debajo, a todo el ancho (listas, textos largos).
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

/** Icono ⓘ con la explicación al pasar el ratón o al enfocarlo con el teclado. */
export function InfoTip({ text }: { text: string }) {
  return (
    <span className="info-tip" tabIndex={0} role="img" aria-label={text} data-tip={text}>
      <Info size={14} aria-hidden />
    </span>
  );
}
