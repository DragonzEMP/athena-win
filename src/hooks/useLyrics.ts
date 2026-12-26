import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

import { getLyrics } from "../lib/ipc";
import type { LyricTimeline } from "../types/lyrics";

export function useLyrics() {
  const [timeline, setTimeline] = useState<LyricTimeline | null>(null);

  const refresh = useCallback(async () => {
    const t = await getLyrics();
    setTimeline(t);
    return t;
  }, []);

  useEffect(() => {
    void refresh();
    const un = listen<LyricTimeline>("lyrics-changed", (e) => {
      setTimeline(e.payload);
    });
    return () => {
      void un.then((f) => f());
    };
  }, [refresh]);

  return { timeline, refresh };
}