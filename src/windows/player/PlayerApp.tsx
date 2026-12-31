import { useCallback, useEffect, useState } from "react";
import { LogicalSize } from "@tauri-apps/api/dpi";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { ArtworkWash } from "../../components/ArtworkWash";
import { KineticLyrics } from "../../components/KineticLyrics";
import { useAccentColor } from "../../hooks/useAccentColor";
import { useAudioFrame } from "../../hooks/useAudioFrame";
import { useLyrics } from "../../hooks/useLyrics";
import { useNowPlaying } from "../../hooks/useNowPlaying";
import { useSettings } from "../../hooks/useSettings";
import { resolveArtworkSrc } from "../../lib/artworkUrl";
import {
  audioStatus,
  closeScreensaver,
  getMediaStatus,
  openScreensaver,
  setOverlayEnabled,
  spotifyConnect,
  spotifyDisconnect,
  ytmConnect,
  ytmDisconnect,
  type PlayerMode,
  type Settings,
} from "../../lib/ipc";
import type { AudioStatus } from "../../types/audio";
import type { MediaStatus } from "../../types/media";
import { AlbumVisualizer } from "./AlbumVisualizer";
import { PlayerDock } from "./PlayerDock";
import { SettingsPopover } from "./SettingsPopover";
import { TransportBar } from "./TransportBar";

export const PLAYER_WIDTH = 920;
export const PLAYER_HEIGHT = 640;

export function PlayerApp() {
  const { display, frameRef } = useAudioFrame();
  const { settings, patch } = useSettings();
  const { nowPlaying, positionMs } = useNowPlaying();
  const { timeline } = useLyrics();
  const { displayHex, rgbString } = useAccentColor(nowPlaying?.accentColor);
  const [status, setStatus] = useState<AudioStatus | null>(null);
  const [mediaStatus, setMediaStatus] = useState<MediaStatus | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [spotifyBusy, setSpotifyBusy] = useState(false);
  const [ytmBusy, setYtmBusy] = useState(false);

  const mode: PlayerMode = settings?.playerMode ?? "compact";

  useEffect(() => {
    void audioStatus().then(setStatus);
    void getMediaStatus().then(setMediaStatus);
    const id = window.setInterval(() => {
      void audioStatus().then(setStatus);
      void getMediaStatus().then(setMediaStatus);
    }, 5000);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    document.documentElement.style.setProperty("--athena-accent-live", displayHex);
  }, [displayHex]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        void closeScreensaver();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  const applyPlayerSize = useCallback(() => {
    void getCurrentWindow().setSize(new LogicalSize(PLAYER_WIDTH, PLAYER_HEIGHT));
  }, []);

  const onPatch = useCallback(
    async (p: Partial<Settings>) => {
      await patch(p);
      if (p.playerMode) {
        applyPlayerSize();
      }
    },
    [patch, applyPlayerSize],
  );

  const toggleOverlay = async () => {
    if (!settings) return;
    await setOverlayEnabled(!settings.overlayEnabled);
  };

  if (!settings) {
    return (
      <div className="relative flex min-h-screen items-center justify-center text-sm text-athena-text-muted">
        Loading…
      </div>
    );
  }

  const frame = display;
  const capturing = status?.capturing ?? frame?.capturing ?? false;
  const artworkSrc = resolveArtworkSrc(nowPlaying);
  const title = nowPlaying?.title?.trim();
  const artist = nowPlaying?.artist?.trim();
  const showArtCard = mode === "compact" && artworkSrc;

  return (
    <div className="relative flex min-h-screen flex-col overflow-hidden">
      <ArtworkWash src={artworkSrc} />

      <header
        data-tauri-drag-region
        className="athena-titlebar relative z-20 flex items-center justify-between px-4 py-2.5"
      >
        <div className="flex items-center gap-3" data-tauri-drag-region>
          <span
            data-tauri-drag-region
            className="text-sm font-semibold tracking-tight text-white/90"
          >
            Athena
          </span>
          {title ? (
            <span
              data-tauri-drag-region
              className="hidden max-w-[14rem] truncate text-xs text-white/45 sm:inline"
            >
              {title}
              {artist ? ` · ${artist}` : ""}
            </span>
          ) : null}
        </div>
        <div className="flex items-center gap-0.5">
          <ChromeButton
            label="Overlay"
            active={settings.overlayEnabled}
            onClick={() => void toggleOverlay()}
          />
          <ChromeButton label="Screen" onClick={() => void openScreensaver()} />
          <ChromeButton label="Settings" onClick={() => setSettingsOpen(true)} />
          <ChromeButton
            label="—"
            onClick={() => void getCurrentWindow().minimize()}
            className="w-8"
          />
          <ChromeButton
            label="✕"
            onClick={() => void getCurrentWindow().hide()}
            className="w-8"
          />
        </div>
      </header>

      <main className="relative z-10 flex min-h-0 flex-1 flex-col overflow-y-auto px-6 pb-28 pt-4">
        {mode === "visualizer" ? (
          <AlbumVisualizer
            artworkSrc={artworkSrc}
            accentRgb={rgbString}
            frameRef={frameRef}
          />
        ) : mode === "lyrics" ? (
          <div className="flex flex-1 flex-col items-center justify-center gap-6 py-8">
            {(title || artist) && (
              <div className="text-center">
                {title ? (
                  <p className="text-lg font-medium tracking-tight text-white/85">{title}</p>
                ) : null}
                {artist ? (
                  <p className="mt-1 text-sm font-light text-white/45">{artist}</p>
                ) : null}
              </div>
            )}
            <KineticLyrics
              timeline={timeline}
              positionMs={positionMs}
              size="player"
              className="max-w-3xl"
            />
          </div>
        ) : (
          <div className="flex flex-1 flex-col items-center justify-center gap-8 py-4">
            {showArtCard ? (
              <div className="relative shrink-0">
                <div
                  className="pointer-events-none absolute -inset-8 rounded-[2rem] opacity-70 blur-3xl"
                  style={{
                    background: `radial-gradient(circle, rgba(${rgbString}, 0.35), transparent 70%)`,
                  }}
                />
                <img
                  src={artworkSrc}
                  alt=""
                  className="relative size-44 rounded-2xl object-cover shadow-2xl ring-1 ring-white/12 sm:size-52"
                />
              </div>
            ) : !artworkSrc ? (
              <div className="flex size-44 items-center justify-center rounded-2xl border border-white/10 bg-black/30 text-sm text-white/40 sm:size-52">
                No artwork
              </div>
            ) : null}

            {(title || artist) && (
              <div className="max-w-md text-center">
                {title ? (
                  <p className="text-xl font-semibold tracking-tight text-white/95 sm:text-2xl">
                    {title}
                  </p>
                ) : null}
                {artist ? (
                  <p className="mt-1.5 text-sm font-light text-white/50 sm:text-base">
                    {artist}
                    {nowPlaying?.source ? (
                      <span className="text-white/30"> · {nowPlaying.source}</span>
                    ) : null}
                  </p>
                ) : null}
              </div>
            )}

            <KineticLyrics
              timeline={timeline}
              positionMs={positionMs}
              size="player"
              className="w-full max-w-3xl"
            />
          </div>
        )}
      </main>

      <div className="pointer-events-none absolute inset-x-0 bottom-0 z-20 flex flex-col items-center gap-3 pb-4">
        <div className="pointer-events-auto">
          <TransportBar nowPlaying={nowPlaying} />
        </div>
        <div className="pointer-events-auto w-full max-w-md px-4">
          <PlayerDock
            mode={mode}
            onChange={(m) => void onPatch({ playerMode: m })}
          />
        </div>
      </div>

      <SettingsPopover
        open={settingsOpen}
        settings={settings}
        nowPlaying={nowPlaying}
        mediaStatus={mediaStatus}
        audioStatus={status}
        audioFrame={frame}
        capturing={capturing}
        spotifyBusy={spotifyBusy}
        ytmBusy={ytmBusy}
        onClose={() => setSettingsOpen(false)}
        onPatch={(p) => void onPatch(p)}
        onSpotifyConnect={() => {
          setSpotifyBusy(true);
          void spotifyConnect()
            .then(() => getMediaStatus().then(setMediaStatus))
            .finally(() => setSpotifyBusy(false));
        }}
        onSpotifyDisconnect={() => {
          setSpotifyBusy(true);
          void spotifyDisconnect()
            .then(() => getMediaStatus().then(setMediaStatus))
            .finally(() => setSpotifyBusy(false));
        }}
        onYtmConnect={() => {
          setYtmBusy(true);
          void ytmConnect()
            .then(() => getMediaStatus().then(setMediaStatus))
            .finally(() => setYtmBusy(false));
        }}
        onYtmDisconnect={() => {
          setYtmBusy(true);
          void ytmDisconnect()
            .then(() => getMediaStatus().then(setMediaStatus))
            .finally(() => setYtmBusy(false));
        }}
      />
    </div>
  );
}

function ChromeButton({
  label,
  onClick,
  active,
  className = "",
}: {
  label: string;
  onClick: () => void;
  active?: boolean;
  className?: string;
}) {
  if (label === "—" || label === "✕") {
    return (
      <button
        type="button"
        onClick={onClick}
        className={`flex h-7 items-center justify-center rounded-md text-sm text-white/50 hover:bg-white/8 hover:text-white/90 ${className}`}
      >
        {label}
      </button>
    );
  }
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded-md px-2.5 py-1 text-[11px] font-medium tracking-wide text-white/55 uppercase transition-colors hover:bg-white/8 hover:text-white/90 ${
        active ? "bg-white/10 text-white/90" : ""
      } ${className}`}
    >
      {label}
    </button>
  );
}