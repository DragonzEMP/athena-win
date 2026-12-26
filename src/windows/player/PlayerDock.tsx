import type { PlayerMode } from "../../lib/ipc";

interface PlayerDockProps {
  mode: PlayerMode;
  onChange: (mode: PlayerMode) => void;
}

const MODES: { id: PlayerMode; label: string }[] = [
  { id: "compact", label: "Now playing" },
  { id: "visualizer", label: "Visualizer" },
  { id: "lyrics", label: "Lyrics" },
];

export function PlayerDock({ mode, onChange }: PlayerDockProps) {
  return (
    <nav className="athena-glass-pill flex gap-0.5 p-1">
      {MODES.map((m) => (
        <button
          key={m.id}
          type="button"
          onClick={() => onChange(m.id)}
          className={`flex-1 rounded-[var(--athena-radius-pill)] px-2 py-2 text-[11px] font-medium tracking-wide uppercase transition-colors ${
            mode === m.id
              ? "bg-white/12 text-white"
              : "text-white/45 hover:text-white/75"
          }`}
        >
          {m.label}
        </button>
      ))}
    </nav>
  );
}