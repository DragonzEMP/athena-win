import { invoke } from "@tauri-apps/api/core";

import type { AudioStatus } from "../types/audio";
import type { LyricTimeline } from "../types/lyrics";
import type { MediaStatus, NowPlaying } from "../types/media";

export type PlayerMode = "compact" | "visualizer" | "lyrics";

export type MonitorTarget = "primary" | "cursor" | "secondary" | "all";

export interface Settings {
  overlayEnabled: boolean;
  glowIntensity: number;
  glowColor: string;
  glowThickness: number;
  glowBlur: number;
  glowReactivity: number;
  autoColorFromArtwork: boolean;
  glowRgb: boolean;
  clock24h: boolean;
  startOverlayOnLaunch: boolean;
  playerMode: PlayerMode;
  monitorTarget: MonitorTarget;
  spotifyClientId: string;
}

export type SettingsPatch = Partial<Settings>;

export function getSettings(): Promise<Settings> {
  return invoke<Settings>("get_settings");
}

export function setSettings(patch: SettingsPatch): Promise<Settings> {
  return invoke<Settings>("set_settings", { patch });
}

export function audioStatus(): Promise<AudioStatus> {
  return invoke<AudioStatus>("audio_status");
}

export function setOverlayEnabled(enabled: boolean): Promise<Settings> {
  return invoke<Settings>("set_overlay_enabled", { enabled });
}

export function openScreensaver(): Promise<void> {
  return invoke("open_screensaver");
}

export function closeScreensaver(): Promise<void> {
  return invoke("close_screensaver");
}

export function getNowPlaying(): Promise<NowPlaying> {
  return invoke<NowPlaying>("get_now_playing");
}

export function getMediaStatus(): Promise<MediaStatus> {
  return invoke<MediaStatus>("get_media_status");
}

export function mediaPlayPause(): Promise<void> {
  return invoke("media_play_pause");
}

export function mediaNext(): Promise<void> {
  return invoke("media_next");
}

export function mediaPrevious(): Promise<void> {
  return invoke("media_previous");
}

export function spotifyConnect(): Promise<void> {
  return invoke("spotify_connect");
}

export function spotifyDisconnect(): Promise<void> {
  return invoke("spotify_disconnect");
}

export function ytmConnect(): Promise<void> {
  return invoke("ytm_connect");
}

export function ytmDisconnect(): Promise<void> {
  return invoke("ytm_disconnect");
}

export function getLyrics(): Promise<LyricTimeline> {
  return invoke<LyricTimeline>("get_lyrics");
}