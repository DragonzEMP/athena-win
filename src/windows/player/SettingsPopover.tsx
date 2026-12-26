import { useId } from "react";

import type { Settings } from "../../lib/ipc";

interface SettingsPopoverProps {
  open: boolean;
  settings: Settings;
  onClose: () => void;
  onPatch: (patch: Partial<Settings>) => void;
}

export function SettingsPopover({
  open,
  settings,
  onClose,
  onPatch,
}: SettingsPopoverProps) {
  const intensityId = useId();
  const colorId = useId();

  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-end justify-center bg-black/40 p-3 backdrop-blur-sm">
      <div className="athena-glass w-full max-w-sm space-y-4 p-4">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-athena-text">Settings</h2>
          <button
            type="button"
            className="rounded-md px-2 py-1 text-xs text-athena-text-muted hover:bg-athena-surface-elevated"
            onClick={onClose}
          >
            Done
          </button>
        </div>

        <label className="block space-y-2" htmlFor={intensityId}>
          <span className="text-xs text-athena-text-muted">Glow intensity</span>
          <input
            id={intensityId}
            type="range"
            min={0}
            max={1}
            step={0.01}
            value={settings.glowIntensity}
            onChange={(e) =>
              onPatch({ glowIntensity: Number.parseFloat(e.target.value) })
            }
            className="w-full accent-athena-accent"
          />
        </label>

        <label className="block space-y-2" htmlFor={colorId}>
          <span className="text-xs text-athena-text-muted">Glow color</span>
          <div className="flex items-center gap-2">
            <input
              id={colorId}
              type="color"
              value={settings.glowColor}
              onChange={(e) => onPatch({ glowColor: e.target.value })}
              className="h-9 w-14 cursor-pointer rounded-md border border-athena-border bg-transparent"
            />
            <span className="text-xs font-mono text-athena-text-muted">
              {settings.glowColor}
            </span>
          </div>
        </label>

        <label className="flex items-center justify-between gap-2 text-sm">
          <span className="text-athena-text-muted">24-hour clock</span>
          <input
            type="checkbox"
            checked={settings.clock24h}
            onChange={(e) => onPatch({ clock24h: e.target.checked })}
            className="size-4 accent-athena-accent"
          />
        </label>

        <label className="flex items-center justify-between gap-2 text-sm">
          <span className="text-athena-text-muted">Start overlay on launch</span>
          <input
            type="checkbox"
            checked={settings.startOverlayOnLaunch}
            onChange={(e) =>
              onPatch({ startOverlayOnLaunch: e.target.checked })
            }
            className="size-4 accent-athena-accent"
          />
        </label>
      </div>
    </div>
  );
}