import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { useAudioFrame } from "../../hooks/useAudioFrame";
import { useSettings } from "../../hooks/useSettings";
import {
  audioStatus,
  openScreensaver,
  setOverlayEnabled,
  type Settings,
} from "../../lib/ipc";
import type { AudioStatus } from "../../types/audio";
import { MeterBar } from "./MeterBar";
import { SettingsPopover } from "./SettingsPopover";

export function PlayerApp() {
  const { display } = useAudioFrame();
  const { settings, patch } = useSettings();
  const [status, setStatus] = useState<AudioStatus | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);

  useEffect(() => {
    void audioStatus().then(setStatus);
    const id = window.setInterval(() => {
      void audioStatus().then(setStatus);
    }, 3000);
    return () => window.clearInterval(id);
  }, []);

  const onPatch = useCallback(
    async (p: Partial<Settings>) => {
      await patch(p);
    },
    [patch],
  );

  const toggleOverlay = async () => {
    if (!settings) return;
    await setOverlayEnabled(!settings.overlayEnabled);
  };

  if (!settings) {
    return (
      <div className="flex min-h-screen items-center justify-center text-sm text-athena-text-muted">
        Loading…
      </div>
    );
  }

  const frame = display;
  const capturing = status?.capturing ?? frame?.capturing ?? false;

  return (
    <div className="flex min-h-screen flex-col">
      <header
        data-tauri-drag-region
        className="flex items-center justify-between border-b border-athena-border/40 px-3 py-2"
      >
        <span
          data-tauri-drag-region
          className="text-sm font-semibold tracking-tight text-athena-text"
        >
          Athena
        </span>
        <div className="flex gap-1">
          <TitleButton label="—" onClick={() => void getCurrentWindow().minimize()} />
          <TitleButton label="✕" onClick={() => void getCurrentWindow().hide()} />
        </div>
      </header>

      <div className="flex flex-1 flex-col gap-4 overflow-y-auto p-4">
        <section className="athena-glass space-y-2 p-3">
          <p className="text-xs font-medium uppercase tracking-wider text-athena-text-muted">
            Audio capture
          </p>
          <p className="text-sm text-athena-text">
            {capturing ? "Listening (loopback)" : "Idle / unavailable"}
          </p>
          <p className="truncate text-xs text-athena-text-muted">
            {status?.deviceName || "Default output"}
            {status?.sampleRate ? ` · ${status.sampleRate} Hz` : ""}
          </p>
          {status?.error ? (
            <p className="text-xs text-red-300/90">{status.error}</p>
          ) : null}
        </section>

        <section className="athena-glass space-y-3 p-3">
          <MeterBar label="Bass" value={frame?.bass ?? 0} accent />
          <MeterBar label="Mid" value={frame?.mid ?? 0} />
          <MeterBar label="Treble" value={frame?.treble ?? 0} />
          <MeterBar label="Beat" value={frame?.beat ?? 0} accent />
          <SpectrumBars values={frame?.spectrum} />
        </section>

        <section className="grid grid-cols-2 gap-2">
          <ActionButton
            active={settings.overlayEnabled}
            onClick={() => void toggleOverlay()}
          >
            {settings.overlayEnabled ? "Overlay on" : "Overlay off"}
          </ActionButton>
          <ActionButton onClick={() => void openScreensaver()}>
            Screensaver
          </ActionButton>
          <ActionButton
            className="col-span-2"
            onClick={() => setSettingsOpen(true)}
          >
            Settings
          </ActionButton>
        </section>
      </div>

      <SettingsPopover
        open={settingsOpen}
        settings={settings}
        onClose={() => setSettingsOpen(false)}
        onPatch={(p) => void onPatch(p)}
      />
    </div>
  );
}

function TitleButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex h-7 w-8 items-center justify-center rounded-md text-sm text-athena-text-muted hover:bg-athena-surface-elevated hover:text-athena-text"
    >
      {label}
    </button>
  );
}

function ActionButton({
  children,
  onClick,
  active,
  className = "",
}: {
  children: React.ReactNode;
  onClick: () => void;
  active?: boolean;
  className?: string;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded-[var(--athena-radius-md)] border border-athena-border px-3 py-2 text-sm transition-colors ${
        active
          ? "bg-athena-accent/20 text-athena-text"
          : "bg-athena-surface text-athena-text-muted hover:text-athena-text"
      } ${className}`}
    >
      {children}
    </button>
  );
}

function SpectrumBars({ values }: { values?: number[] }) {
  const bars = values ?? Array.from({ length: 16 }, () => 0);
  return (
    <div className="flex h-12 items-end gap-0.5 pt-2">
      {bars.map((v, i) => (
        <div
          key={i}
          className="flex-1 rounded-t bg-athena-accent/80"
          style={{ height: `${Math.max(4, v * 100)}%` }}
        />
      ))}
    </div>
  );
}