interface MeterBarProps {
  label: string;
  value: number;
  accent?: boolean;
}

export function MeterBar({ label, value, accent }: MeterBarProps) {
  const pct = Math.round(value * 100);
  return (
    <div className="space-y-1">
      <div className="flex justify-between text-[10px] uppercase tracking-wider text-athena-text-muted">
        <span>{label}</span>
        <span>{pct}%</span>
      </div>
      <div className="h-1.5 overflow-hidden rounded-full bg-athena-border/30">
        <div
          className={`h-full rounded-full transition-[width] duration-75 ${
            accent ? "bg-athena-accent-glow" : "bg-athena-accent"
          }`}
          style={{ width: `${pct}%` }}
        />
      </div>
    </div>
  );
}