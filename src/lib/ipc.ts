import { invoke } from "@tauri-apps/api/core";

import type { AudioStatus } from "../types/audio";

export interface Settings {
  overlayEnabled: boolean;
  glowIntensity: number;
  glowColor: string;
  clock24h: boolean;
  startOverlayOnLaunch: boolean;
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