import { useEffect, useId, useState, type ReactNode } from "react";

import { queryAutostartEnabled, setAutostartEnabled } from "../../lib/autostart";
import { openScreensaver, setOverlayEnabled } from "../../lib/ipc";
import type { AudioFrame, AudioStatus } from "../../types/audio";
import type { MediaStatus, NowPlaying } from "../../types/media";
import type { Settings } from "../../lib/ipc";
import { GlowColorPicker } from "./GlowColorPicker";
import { MeterBar } from "./MeterBar";

const DRAWER_WIDTH = "min(19rem, 88vw)";

interface SettingsPopoverProps {
  open: boolean;
  settings: Settings;
  nowPlaying: NowPlaying | null;
  mediaStatus: MediaStatus | null;
  audioStatus: AudioStatus | null;
  audioFrame: AudioFrame | null;
  capturing: boolean;
  spotifyBusy: boolean;
  ytmBusy: boolean;
  onClose: () => void;
  onPatch: (patch: Partial<Settings>) => void;
  onSpotifyConnect: () => void;
  onSpotifyDisconnect: () => void;
  onYtmConnect: () => void;
  onYtmDisconnect: () => void;
}

export function SettingsPopover({
  open,
  settings,
  nowPlaying,
  mediaStatus,
  audioStatus,
  audioFrame,
  capturing,
  spotifyBusy,
  ytmBusy,
  onClose,
  onPatch,
  onSpotifyConnect,
  onSpotifyDisconnect,
  onYtmConnect,
  onYtmDisconnect,
}: SettingsPopoverProps) {
  const intensityId = useId();
  const thicknessId = useId();
  const blurId = useId();
  const reactivityId = useId();
  const spotifyIdId = useId();

  const spotifyConnected = mediaStatus?.spotify.connected ?? false;
  const ytmAvailable = mediaStatus?.ytm.available ?? false;
  const ytmConnected = mediaStatus?.ytm.connected ?? false;
  const frame = audioFrame;
  const accent = settings.glowColor;

  const [autostartEnabled, setAutostartEnabledState] = useState(false);
  const [autostartAvailable, setAutostartAvailable] = useState(false);

  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    void queryAutostartEnabled().then((enabled) => {
      if (cancelled) return;
      if (enabled === null) {
        setAutostartAvailable(false);
        return;
      }
      setAutostartAvailable(true);
      setAutostartEnabledState(enabled);
    });
    return () => {
      cancelled = true;
    };
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  return (
    <div
      className={`fixed inset-0 z-[60] flex justify-end transition-[visibility] duration-300 ${
        open ? "visible" : "pointer-events-none invisible delay-300"
      }`}
      aria-hidden={!open}
    >
      <button
        type="button"
        tabIndex={open ? 0 : -1}
        aria-label="Close settings"
        onClick={onClose}
        className={`min-w-0 flex-1 bg-black/25 backdrop-blur-[2px] transition-opacity duration-300 ${
          open ? "opacity-100" : "opacity-0"
        }`}
      />

      <aside
        role="dialog"
        aria-modal="true"
        aria-label="Settings"
        style={{ width: DRAWER_WIDTH }}
        className={`flex h-full max-h-screen shrink-0 flex-col border-l border-white/10 bg-black/80 shadow-[-16px_0_48px_rgba(0,0,0,0.55)] backdrop-blur-xl transition-transform duration-300 ease-out ${
          open ? "translate-x-0" : "translate-x-full"
        }`}
      >
        <header className="flex shrink-0 items-center justify-between border-b border-white/8 px-4 py-3.5">
          <h2 className="text-sm font-medium tracking-tight text-white/90">Settings</h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md px-2.5 py-1 text-[11px] font-medium tracking-wide text-white/50 uppercase transition-colors hover:bg-white/8 hover:text-white/85"
          >
            Done
          </button>
        </header>

        <div className="min-h-0 flex-1 space-y-5 overflow-y-auto px-4 py-4">
          <section className="space-y-4">
            <SectionLabel>Color &amp; glow</SectionLabel>

            <div className="flex items-center justify-between gap-3">
              <span className="text-sm text-white/55">Glow mode</span>
              <div className="athena-glass-pill flex gap-0.5 p-0.5">
                <GlowModeButton
                  active={!settings.glowRgb}
                  onClick={() => onPatch({ glowRgb: false })}
                >
                  Accent
                </GlowModeButton>
                <GlowModeButton
                  active={settings.glowRgb}
                  onClick={() => onPatch({ glowRgb: true })}
                >
                  RGB
                </GlowModeButton>
              </div>
            </div>

            <ToggleRow
              label="Auto color from artwork"
              checked={settings.autoColorFromArtwork}
              disabled={settings.glowRgb}
              onChange={(v) => onPatch({ autoColorFromArtwork: v })}
            />

            <GlowColorPicker
              value={settings.glowColor}
              disabled={settings.autoColorFromArtwork || settings.glowRgb}
              onChange={(hex) => onPatch({ glowColor: hex })}
            />

            <SliderRow
              id={intensityId}
              label="Intensity"
              value={settings.glowIntensity}
              accent={accent}
              onChange={(v) => onPatch({ glowIntensity: v })}
            />
            <SliderRow
              id={thicknessId}
              label="Thickness"
              value={settings.glowThickness}
              accent={accent}
              onChange={(v) => onPatch({ glowThickness: v })}
            />
            <SliderRow
              id={blurId}
              label="Blur"
              value={settings.glowBlur}
              accent={accent}
              onChange={(v) => onPatch({ glowBlur: v })}
            />
            <SliderRow
              id={reactivityId}
              label="Audio reactivity"
              value={settings.glowReactivity}
              accent={accent}
              onChange={(v) => onPatch({ glowReactivity: v })}
            />
          </section>

          <section className="space-y-3 border-t border-white/8 pt-4">
            <SectionLabel>App</SectionLabel>

            <ToggleRow
              label="Enable overlay"
              checked={settings.overlayEnabled}
              onChange={(v) => void setOverlayEnabled(v)}
            />

            <ToggleRow
              label="Start overlay on launch"
              checked={settings.startOverlayOnLaunch}
              onChange={(v) => onPatch({ startOverlayOnLaunch: v })}
            />

            {autostartAvailable ? (
              <ToggleRow
                label="Launch at Windows startup"
                checked={autostartEnabled}
                onChange={(v) => {
                  void setAutostartEnabled(v).then((ok) => {
                    if (ok) setAutostartEnabledState(v);
                  });
                }}
              />
            ) : null}

            <div className="space-y-1.5">
              <span className="text-sm text-white/55">Screensaver monitor</span>
              <div className="athena-glass-pill flex flex-wrap gap-0.5 p-0.5">
                <MonitorTargetButton
                  active={(settings.monitorTarget ?? "primary") === "primary"}
                  onClick={() => onPatch({ monitorTarget: "primary" })}
                >
                  Primary
                </MonitorTargetButton>
                <MonitorTargetButton
                  active={(settings.monitorTarget ?? "primary") === "cursor"}
                  onClick={() => onPatch({ monitorTarget: "cursor" })}
                >
                  Cursor
                </MonitorTargetButton>
                <MonitorTargetButton
                  active={(settings.monitorTarget ?? "primary") === "secondary"}
                  onClick={() => onPatch({ monitorTarget: "secondary" })}
                >
                  2nd
                </MonitorTargetButton>
                <MonitorTargetButton
                  active={(settings.monitorTarget ?? "primary") === "all"}
                  onClick={() => onPatch({ monitorTarget: "all" })}
                >
                  All
                </MonitorTargetButton>
              </div>
              <p className="text-[10px] leading-relaxed text-white/32">
                Overlay uses the same target. 2nd is the first non-primary display (falls back to
                primary if only one monitor). All: clock + lyrics on primary, neon blackout on other
                displays.
              </p>
            </div>

            <div className="flex items-center justify-between gap-3">
              <span className="text-sm text-white/55">Clock</span>
              <div className="athena-glass-pill flex gap-0.5 p-0.5">
                <ClockFormatButton
                  active={!settings.clock24h}
                  onClick={() => onPatch({ clock24h: false })}
                >
                  12h
                </ClockFormatButton>
                <ClockFormatButton
                  active={settings.clock24h}
                  onClick={() => onPatch({ clock24h: true })}
                >
                  24h
                </ClockFormatButton>
              </div>
            </div>

            <button
              type="button"
              onClick={() => void openScreensaver()}
              className="w-full rounded-[var(--athena-radius-md)] border border-white/10 bg-white/5 py-2.5 text-xs font-medium tracking-wide text-white/75 uppercase transition-colors hover:bg-white/10 hover:text-white"
            >
              Open screensaver
            </button>
          </section>

          <CollapsibleSection title="Media connectors" defaultOpen={false}>
            <div className="space-y-4">
              <div className="space-y-2">
                <p className="text-[10px] font-medium tracking-wider text-white/40 uppercase">
                  Spotify
                </p>
                <label className="block space-y-1" htmlFor={spotifyIdId}>
                  <span className="text-[11px] text-white/45">Client ID</span>
                  <input
                    id={spotifyIdId}
                    type="text"
                    value={settings.spotifyClientId}
                    onChange={(e) => onPatch({ spotifyClientId: e.target.value })}
                    placeholder="Developer dashboard"
                    className="w-full rounded-lg border border-white/10 bg-black/40 px-2.5 py-2 text-xs text-white/90 placeholder:text-white/25"
                  />
                </label>
                <ConnectorActions
                  status={spotifyConnected ? "Connected" : "Not connected"}
                  connected={spotifyConnected}
                  busy={spotifyBusy}
                  canConnect={!!settings.spotifyClientId.trim()}
                  onConnect={onSpotifyConnect}
                  onDisconnect={onSpotifyDisconnect}
                />
              </div>

              <div className="space-y-2 border-t border-white/8 pt-3">
                <p className="text-[10px] font-medium tracking-wider text-white/40 uppercase">
                  YouTube Music
                </p>
                <p className="text-[11px] leading-relaxed text-white/45">
                  {ytmAvailable
                    ? ytmConnected
                      ? "YTMDesktop companion connected"
                      : "Companion detected — authorize in app"
                    : "Companion not running"}
                </p>
                {mediaStatus?.ytm.error ? (
                  <p className="text-[11px] text-red-300/90">{mediaStatus.ytm.error}</p>
                ) : null}
                <p className="text-[10px] text-white/30">
                  WS bridge: {mediaStatus?.bridge.clients ?? 0} client(s)
                </p>
                <ConnectorActions
                  status={ytmConnected ? "Connected" : "Disconnected"}
                  connected={ytmConnected}
                  busy={ytmBusy}
                  canConnect={ytmAvailable}
                  onConnect={onYtmConnect}
                  onDisconnect={onYtmDisconnect}
                />
              </div>
            </div>
          </CollapsibleSection>

          <CollapsibleSection title="Audio diagnostics" defaultOpen={false}>
            <div className="space-y-3">
              <SmtcMetadataPanel nowPlaying={nowPlaying} />
              <p className="text-sm text-white/75">
                {capturing ? "Listening (WASAPI loopback)" : "Idle / unavailable"}
              </p>
              <p className="truncate text-[11px] text-white/40">
                {audioStatus?.deviceName || "Default output"}
                {audioStatus?.sampleRate ? ` · ${audioStatus.sampleRate} Hz` : ""}
              </p>
              {audioStatus?.error ? (
                <p className="text-[11px] text-red-300/90">{audioStatus.error}</p>
              ) : null}
              <MeterBar label="Bass" value={frame?.bass ?? 0} accent />
              <MeterBar label="Mid" value={frame?.mid ?? 0} />
              <MeterBar label="Treble" value={frame?.treble ?? 0} />
              <MeterBar label="Beat" value={frame?.beat ?? 0} accent />
              <SpectrumBars values={frame?.spectrum} accent={accent} />
            </div>
          </CollapsibleSection>
        </div>
      </aside>
    </div>
  );
}

function formatMs(ms: number | undefined): string {
  if (ms == null || ms === 0) return "—";
  const sec = Math.floor(ms / 1000);
  const m = Math.floor(sec / 60);
  const s = sec % 60;
  return `${m}:${s.toString().padStart(2, "0")}`;
}

function SmtcMetadataPanel({ nowPlaying }: { nowPlaying: NowPlaying | null }) {
  if (!nowPlaying?.title) {
    return (
      <p className="text-[11px] text-white/40">Now playing: no SMTC session detected.</p>
    );
  }
  const art = nowPlaying.artworkPath ? "yes" : "no";
  return (
    <div className="rounded-lg border border-white/8 bg-black/35 px-2.5 py-2 font-mono text-[10px] leading-relaxed text-white/50">
      <p>
        <span className="text-white/30">source</span> {nowPlaying.source}
        {nowPlaying.isPlaying ? " · playing" : " · paused"}
      </p>
      {nowPlaying.trackId ? (
        <p className="break-all">
          <span className="text-white/30">track_id</span> {nowPlaying.trackId}
        </p>
      ) : null}
      <p className="break-words">
        <span className="text-white/30">title</span> {nowPlaying.title ?? "—"}
      </p>
      <p className="break-words">
        <span className="text-white/30">artist</span>{" "}
        {nowPlaying.artist?.trim() ? nowPlaying.artist : "—"}
      </p>
      <p>
        <span className="text-white/30">duration</span> {formatMs(nowPlaying.durationMs)} ·{" "}
        <span className="text-white/30">pos</span> {formatMs(nowPlaying.positionMs)}
      </p>
      <p>
        <span className="text-white/30">artwork</span> {art}
        {nowPlaying.accentColor ? ` · accent ${nowPlaying.accentColor}` : ""}
      </p>
    </div>
  );
}

function SectionLabel({ children }: { children: ReactNode }) {
  return (
    <p className="text-[10px] font-semibold tracking-[0.2em] text-white/40 uppercase">
      {children}
    </p>
  );
}

function ToggleRow({
  label,
  checked,
  disabled,
  onChange,
}: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <div className="flex items-center justify-between gap-3">
      <span className={`text-sm ${disabled ? "text-white/32" : "text-white/55"}`}>{label}</span>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        disabled={disabled}
        onClick={() => onChange(!checked)}
        className={`relative h-6 w-11 shrink-0 rounded-full transition-colors disabled:opacity-40 ${
          checked ? "bg-white/25" : "bg-white/10"
        }`}
      >
        <span
          className={`absolute top-0.5 left-0.5 size-5 rounded-full bg-white shadow transition-transform ${
            checked ? "translate-x-5" : "translate-x-0"
          }`}
        />
      </button>
    </div>
  );
}

function SliderRow({
  id,
  label,
  value,
  accent,
  onChange,
}: {
  id: string;
  label: string;
  value: number;
  accent: string;
  onChange: (v: number) => void;
}) {
  return (
    <label className="block space-y-1.5" htmlFor={id}>
      <div className="flex justify-between text-[11px] text-white/45">
        <span>{label}</span>
        <span className="tabular-nums text-white/30">{Math.round(value * 100)}%</span>
      </div>
      <input
        id={id}
        type="range"
        min={0}
        max={1}
        step={0.01}
        value={value}
        onChange={(e) => onChange(Number.parseFloat(e.target.value))}
        className="w-full"
        style={{ accentColor: accent }}
      />
    </label>
  );
}

function GlowModeButton({
  children,
  active,
  onClick,
}: {
  children: ReactNode;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded-[var(--athena-radius-pill)] px-3 py-1 text-[10px] font-medium tracking-wide uppercase transition-colors ${
        active
          ? "bg-white/12 text-white"
          : "text-white/40 hover:text-white/65"
      }`}
    >
      {children}
    </button>
  );
}

function ClockFormatButton({
  children,
  active,
  onClick,
}: {
  children: ReactNode;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded-[var(--athena-radius-pill)] px-3 py-1 text-[10px] font-medium tracking-wide uppercase transition-colors ${
        active ? "bg-white/12 text-white" : "text-white/40 hover:text-white/65"
      }`}
    >
      {children}
    </button>
  );
}

function MonitorTargetButton({
  children,
  active,
  onClick,
}: {
  children: ReactNode;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded-[var(--athena-radius-pill)] px-2.5 py-1 text-[10px] font-medium tracking-wide transition-colors ${
        active ? "bg-white/12 text-white" : "text-white/40 hover:text-white/65"
      }`}
    >
      {children}
    </button>
  );
}

function CollapsibleSection({
  title,
  defaultOpen,
  children,
}: {
  title: string;
  defaultOpen: boolean;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <section className="border-t border-white/8 pt-3">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="flex w-full items-center justify-between gap-2 py-1 text-left"
        aria-expanded={open}
      >
        <SectionLabel>{title}</SectionLabel>
        <span
          className={`text-white/35 transition-transform duration-200 ${open ? "rotate-180" : ""}`}
          aria-hidden
        >
          ▾
        </span>
      </button>
      {open ? <div className="pt-3">{children}</div> : null}
    </section>
  );
}

function ConnectorActions({
  status,
  connected,
  busy,
  canConnect,
  onConnect,
  onDisconnect,
}: {
  status: string;
  connected: boolean;
  busy: boolean;
  canConnect: boolean;
  onConnect: () => void;
  onDisconnect: () => void;
}) {
  return (
    <div className="flex items-center justify-between gap-2">
      <span className="text-[11px] text-white/40">{status}</span>
      {connected ? (
        <button
          type="button"
          disabled={busy}
          onClick={onDisconnect}
          className="rounded-md border border-white/10 px-2.5 py-1 text-[10px] text-white/70 hover:bg-white/8"
        >
          Disconnect
        </button>
      ) : (
        <button
          type="button"
          disabled={busy || !canConnect}
          onClick={onConnect}
          className="rounded-md bg-white/10 px-2.5 py-1 text-[10px] text-white/85 hover:bg-white/15 disabled:opacity-35"
        >
          Connect
        </button>
      )}
    </div>
  );
}

function SpectrumBars({ values, accent }: { values?: number[]; accent: string }) {
  const bars = values ?? Array.from({ length: 16 }, () => 0);
  return (
    <div className="flex h-10 items-end gap-0.5 pt-1">
      {bars.map((v, i) => (
        <div
          key={i}
          className="flex-1 rounded-t"
          style={{
            height: `${Math.max(4, v * 100)}%`,
            backgroundColor: `${accent}cc`,
          }}
        />
      ))}
    </div>
  );
}