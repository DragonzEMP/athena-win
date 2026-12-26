import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";

import { getNowPlaying } from "../lib/ipc";
import type { NowPlaying } from "../types/media";

const POSITION_SEEK_THRESHOLD_MS = 2_500;

export function interpolatePositionMs(np: NowPlaying, at = Date.now()): number {
  const base = np.positionMs ?? 0;
  if (!np.isPlaying) return base;
  const elapsed = Math.max(0, at - np.updatedAt);
  const dur = np.durationMs;
  const next = base + elapsed;
  if (dur != null && dur > 0) return Math.min(next, dur);
  return next;
}

function mergeSnapshot(
  prev: NowPlaying | null,
  incoming: NowPlaying,
  currentInterpolatedMs: number,
): NowPlaying {
  if (!prev || prev.trackId !== incoming.trackId) {
    return incoming;
  }
  if (prev.isPlaying !== incoming.isPlaying) {
    return incoming;
  }
  const anchored = interpolatePositionMs(incoming);
  if (Math.abs(anchored - currentInterpolatedMs) > POSITION_SEEK_THRESHOLD_MS) {
    return incoming;
  }
  return {
    ...incoming,
    positionMs: prev.positionMs,
    updatedAt: prev.updatedAt,
  };
}

export function useNowPlaying() {
  const [nowPlaying, setNowPlaying] = useState<NowPlaying | null>(null);
  const ref = useRef<NowPlaying | null>(null);
  const positionRef = useRef(0);
  const [positionMs, setPositionMs] = useState(0);

  const applySnapshot = useCallback((incoming: NowPlaying) => {
    const merged = mergeSnapshot(
      ref.current,
      incoming,
      positionRef.current,
    );
    ref.current = merged;
    setNowPlaying(merged);
    const pos = interpolatePositionMs(merged);
    positionRef.current = pos;
    setPositionMs(pos);
  }, []);

  const refresh = useCallback(async () => {
    const np = await getNowPlaying();
    applySnapshot(np);
    return np;
  }, [applySnapshot]);

  useEffect(() => {
    void refresh();
    const un = listen<NowPlaying>("now-playing", (e) => {
      applySnapshot(e.payload);
    });
    return () => {
      void un.then((f) => f());
    };
  }, [refresh, applySnapshot]);

  useEffect(() => {
    let id = 0;
    const tick = () => {
      const np = ref.current;
      if (np) {
        const pos = interpolatePositionMs(np);
        positionRef.current = pos;
        setPositionMs(pos);
      }
      id = requestAnimationFrame(tick);
    };
    id = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(id);
  }, []);

  return { nowPlaying, positionMs, refresh };
}