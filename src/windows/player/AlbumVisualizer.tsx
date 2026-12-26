import { useCallback, useRef, useState, type RefObject } from "react";

import { useAudioFrameRaf } from "../../hooks/useAudioFrame";
import type { AudioFrame } from "../../types/audio";

interface AlbumVisualizerProps {
  artworkSrc: string | null;
  accentRgb: string;
  frameRef: RefObject<AudioFrame | null>;
}

export function AlbumVisualizer({
  artworkSrc,
  accentRgb,
  frameRef,
}: AlbumVisualizerProps) {
  const [pulse, setPulse] = useState(0);
  const [split, setSplit] = useState(0);

  const onFrame = useCallback((frame: AudioFrame) => {
    const p = Math.min(1, frame.bass * 0.75 + frame.beat * 0.9);
    setPulse((v) => v * 0.85 + p * 0.15);
    setSplit((v) => v * 0.8 + frame.beat * 0.2);
  }, []);

  useAudioFrameRaf(frameRef, onFrame);
  const wrapRef = useRef<HTMLDivElement>(null);

  const scale = 1 + pulse * 0.1;
  const offset = split * 8;

  return (
    <div
      ref={wrapRef}
      className="relative flex min-h-[min(52vh,28rem)] flex-1 items-center justify-center overflow-hidden py-4"
    >
      <div
        className="pointer-events-none absolute inset-0 opacity-75"
        style={{
          background: `radial-gradient(circle at 50% 52%, rgba(${accentRgb}, 0.42), transparent 62%)`,
          filter: `blur(${32 + pulse * 48}px)`,
        }}
      />
      {artworkSrc ? (
        <div className="relative size-[min(58vw,18rem)] sm:size-72">
          <img
            src={artworkSrc}
            alt=""
            className="absolute inset-0 size-full rounded-3xl object-cover opacity-35 mix-blend-screen"
            style={{
              transform: `translate(${-offset}px, 0) scale(${scale})`,
              filter: "saturate(1.45)",
            }}
          />
          <img
            src={artworkSrc}
            alt=""
            className="absolute inset-0 size-full rounded-3xl object-cover opacity-35 mix-blend-screen"
            style={{
              transform: `translate(${offset}px, 0) scale(${scale})`,
              filter: "hue-rotate(85deg) saturate(1.25)",
            }}
          />
          <img
            src={artworkSrc}
            alt=""
            className="relative size-full rounded-3xl object-cover shadow-[0_24px_80px_rgba(0,0,0,0.65)] ring-1 ring-white/10"
            style={{
              transform: `scale(${scale})`,
              boxShadow: `0 0 ${48 + pulse * 96}px rgba(${accentRgb}, ${0.28 + pulse * 0.4})`,
            }}
          />
        </div>
      ) : (
        <div
          className="flex size-72 items-center justify-center rounded-3xl border border-white/10 bg-black/25 text-sm text-white/40"
          style={{ transform: `scale(${scale})` }}
        >
          No artwork
        </div>
      )}
    </div>
  );
}