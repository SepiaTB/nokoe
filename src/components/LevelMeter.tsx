type Props = {
  label: string;
  /** Normalized level, 0..1. */
  level: number;
  active: boolean;
  hint?: string;
};

export function LevelMeter({ label, level, active, hint }: Props) {
  return (
    <div className={`meter${active ? "" : " inactive"}`} title={hint}>
      <span className="meter-label">{label}</span>
      <div className="meter-track">
        <div
          className="meter-fill"
          style={{ transform: `scaleX(${active ? Math.min(1, Math.max(0, level)) : 0})` }}
        />
      </div>
    </div>
  );
}
