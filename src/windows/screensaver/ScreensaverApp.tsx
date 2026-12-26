import { useCallback, useEffect, useRef, useState } from "react";

import { useAudioFrame, useAudioFrameRaf } from "../../hooks/useAudioFrame";
import { useSettings } from "../../hooks/useSettings";
import { closeScreensaver } from "../../lib/ipc";
import type { AudioFrame } from "../../types/audio";

const GRACE_MS = 1000;

function hexToRgb(hex: string): string {
  const h = hex.replace("#", "");
  if (h.length !== 6) return "34, 211, 238";
  const r = Number.parseInt(h.slice(0, 2), 16);
  const g = Number.parseInt(h.slice(2, 4), 16);
  const b = Number.parseInt(h.slice(4, 6), 16);
  return `${r}, ${g}, ${b}`;
}

export function ScreensaverApp() {
  const { settings } = useSettings();
  const { frameRef } = useAudioFrame();
  const [now, setNow] = useState(() => new Date());
  const [lyricPhase, setLyricPhase] = useState(0);
  const [edgeGlow, setEdgeGlow] = useState(0);
  const graceAt = useRef(0);

  useEffect(() => {
    graceAt.current = performance.now() + GRACE_MS;
    const tick = () => setNow(new Date());
    const id = window.setInterval(tick, 1000);
    return () => window.clearInterval(id);
  }, []);

  const dismiss = useCallback(() => {
    void closeScreensaver();
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") dismiss();
    };
    const onMove = () => {
      if (performance.now() < graceAt.current) return;
      dismiss();
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousemove", onMove);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousemove", onMove);
    };
  }, [dismiss]);

  const onFrame = useCallback((frame: AudioFrame) => {
    const energy = Math.min(1, frame.bass * 0.5 + frame.beat);
    setEdgeGlow((g) => g * 0.9 + energy * 0.1);
    if (frame.beatFlag) {
      setLyricPhase((p) => (p + 1) % 1000);
    }
  }, []);

  useAudioFrameRaf(frameRef, onFrame);

  const clock24 = settings?.clock24h ?? true;
  const timeStr = now.toLocaleTimeString(undefined, {
    hour: "2-digit",
    minute: "2-digit",
    second: clock24 ? undefined : undefined,
    hour12: !clock24,
  });
  const dateStr = now.toLocaleDateString(undefined, {
    weekday: "long",
    month: "long",
    day: "numeric",
  });

  const color = settings?.glowColor ?? "#22d3ee";
  const intensity = settings?.glowIntensity ?? 0.75;
  const rgb = hexToRgb(color);
  const spread = 8 + edgeGlow * 40;
  const alpha = edgeGlow * intensity * 0.45;

  return (
    <div className="athena-screensaver-root relative flex min-h-screen flex-col bg-black text-white">
      <div
        className="pointer-events-none absolute inset-0"
        style={{
          boxShadow: `inset 0 0 ${spread * 2}px rgba(${rgb}, ${alpha})`,
        }}
      />

      <header className="relative z-10 flex flex-col items-center gap-1 pt-10">
        <p className="text-sm font-light tracking-[0.25em] text-white/50 uppercase">
          {dateStr}
        </p>
        <p className="text-5xl font-extralight tabular-nums tracking-tight text-white/90">
          {timeStr}
        </p>
      </header>

      <main className="relative z-10 flex flex-1 items-center justify-center px-8">
        <p
          key={lyricPhase}
          className="max-w-3xl text-center text-3xl font-light tracking-wide text-white/80 transition-all duration-700 ease-out"
          style={{
            opacity: 0.55 + edgeGlow * 0.45,
            transform: `translateY(${edgeGlow * -6}px) scale(${1 + edgeGlow * 0.02})`,
          }}
        >
          Feel the rhythm — kinetic lyrics arrive soon
        </p>
      </main>
    </div>
  );
}