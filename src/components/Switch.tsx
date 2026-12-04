type Props = {
  checked: boolean;
  onChange: (checked: boolean) => void;
  /** Texto para lectores de pantalla y tests. */
  label: string;
};

/** Interruptor de encendido y apagado. */
export function Switch({ checked, onChange, label }: Props) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className="switch"
      onClick={() => onChange(!checked)}
    >
      <span className="switch-thumb" />
    </button>
  );
}
