import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

import { getSettings, type Settings, setSettings, type SettingsPatch } from "../lib/ipc";

export function useSettings() {
  const [settings, setLocal] = useState<Settings | null>(null);

  const refresh = useCallback(async () => {
    const s = await getSettings();
    setLocal(s);
    return s;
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