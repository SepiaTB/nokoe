type Props = {
  checked: boolean;
  onChange: (checked: boolean) => void;
  /** Text for screen readers and tests. */
  label: string;
};

/** On/off switch. */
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
