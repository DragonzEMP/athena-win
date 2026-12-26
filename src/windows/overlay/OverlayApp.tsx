import { useCallback, useRef, useState } from "react";

import { useAudioFrame, useAudioFrameRaf } from "../../hooks/useAudioFrame";
import { useSettings } from "../../hooks/useSettings";
import type { AudioFrame } from "../../types/audio";

function hexToRgb(hex: string): string {
  const h = hex.replace("#", "");
  if (h.length !== 6) return "34, 211, 238";
  const r = Number.parseInt(h.slice(0, 2), 16);
  const g = Number.parseInt(h.slice(2, 4), 16);
  const b = Number.parseInt(h.slice(4, 6), 16);
  return `${r}, ${g}, ${b}`;
}

export function OverlayApp() {
  const { settings } = useSettings();
  const { frameRef } = useAudioFrame();
  const rootRef = useRef<HTMLDivElement>(null);
  const [glow, setGlow] = useState(0);

  const onFrame = useCallback((frame: AudioFrame) => {
    const energy = Math.min(1, frame.bass * 0.65 + frame.beat * 0.85);
    setGlow((g) => g * 0.82 + energy * 0.18);
  }, []);

  useAudioFrameRaf(frameRef, onFrame);

  const color = settings?.glowColor ?? "#22d3ee";
  const intensity = settings?.glowIntensity ?? 0.75;
  const rgb = hexToRgb(color);
  const alpha = Math.min(1, glow * intensity + 0.08);
  const spread = 24 + glow * 80;

  return (
    <div ref={rootRef} className="athena-overlay-root pointer-events-none fixed inset-0">
      <div
        className="absolute inset-0"
        style={{
          boxShadow: `
            inset 0 ${spread}px ${spread * 2}px rgba(${rgb}, ${alpha}),
            inset 0 -${spread}px ${spread * 2}px rgba(${rgb}, ${alpha}),
            inset ${spread}px 0 ${spread * 2}px rgba(${rgb}, ${alpha * 0.85}),
            inset -${spread}px 0 ${spread * 2}px rgba(${rgb}, ${alpha * 0.85})
          `,
        }}
      />
      <div
        className="absolute inset-0 opacity-70"
        style={{
          background: `
            linear-gradient(to bottom, rgba(${rgb}, ${alpha * 0.45}), transparent 12%),
            linear-gradient(to top, rgba(${rgb}, ${alpha * 0.45}), transparent 12%),
            linear-gradient(to right, rgba(${rgb}, ${alpha * 0.35}), transparent 8%),
            linear-gradient(to left, rgba(${rgb}, ${alpha * 0.35}), transparent 8%)
          `,
        }}
      />
    </div>
  );
}