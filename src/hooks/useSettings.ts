import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

import { getSettings, type Settings, setSettings, type SettingsPatch } from "../lib/ipc";

export function useSettings() {
  const [settings, setLocal] = useState<Settings | null>(null);

  const refresh = useCallback(async () => {
    const delays = [0, 120, 400, 900];
    let lastErr: unknown;
    for (const delay of delays) {
      if (delay > 0) {
        await new Promise((r) => setTimeout(r, delay));
      }
      try {
        const s = await getSettings();
        setLocal(s);
        return s;
      } catch (e) {
        lastErr = e;
        console.warn("[athena] get_settings retry failed:", e);
      }
    }
    console.error("[athena] get_settings failed after retries:", lastErr);
    return null;
  }, []);

  useEffect(() => {
    void refresh();
    const unlisten = listen<Settings>("settings-changed", (e) => {
      setLocal(e.payload);
    });
    return () => {
      void unlisten.then((f) => f());
    };
  }, [refresh]);

  const patch = useCallback(async (p: SettingsPatch) => {
    const next = await setSettings(p);
    setLocal(next);
    return next;
  }, []);

  return { settings, refresh, patch };
}