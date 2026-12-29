import { isTauri } from "@tauri-apps/api/core";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";

export async function queryAutostartEnabled(): Promise<boolean | null> {
  if (!isTauri()) return null;
  try {
    return await isEnabled();
  } catch {
    return null;
  }
}

export async function setAutostartEnabled(enabled: boolean): Promise<boolean> {
  if (!isTauri()) return false;
  try {
    if (enabled) {
      await enable();
    } else {
      await disable();
    }
    return true;
  } catch {
    return false;
  }
}