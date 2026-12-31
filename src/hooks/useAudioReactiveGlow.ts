import { useRef, useState } from "react";

import type { AudioFrame } from "../types/audio";

import { useAudioFrameRaf } from "./useAudioFrame";

export type GlowSpectrum = {
  bass: number;
  mid: number;
  treble: number;
  beat: number;
  phase: number;
};

const INITIAL: GlowSpectrum = {
  bass: 0,
  mid: 0,
  treble: 0,
  beat: 0,
  phase: 0,
};

function smoothFollow(
  current: number,
  target: number,
  attack: number,
  release: number,
): number {
  const rate = target > current ? attack : release;
  return current + (target - current) * rate;
}

function clampDtScale(dtMs: number): number {
  const scale = dtMs / (1000 / 60);
  return Math.min(2, Math.max(0.5, scale));
}

/**
 * Slow attack, silky release smoothing on bass/mid/treble/beat for neon edge glow.
 */
export function useAudioReactiveGlow(
  frameRef: React.RefObject<AudioFrame | null>,
  reactivity = 0.7,
): GlowSpectrum {
  const smoothed = useRef({ ...INITIAL });
  const lastFrameAt = useRef<number | null>(null);
  const [display, setDisplay] = useState<GlowSpectrum>(INITIAL);

  useAudioFrameRaf(frameRef, (frame) => {
    const now = performance.now();
    const dtMs =
      lastFrameAt.current === null ? 1000 / 60 : now - lastFrameAt.current;
    lastFrameAt.current = now;
    const dtScale = clampDtScale(dtMs);

    const attack = 0.07 + reactivity * 0.1;
    const release = 0.014 + reactivity * 0.01;
    const s = smoothed.current;

    s.bass = smoothFollow(s.bass, Math.min(1, frame.bass), attack, release);
    s.mid = smoothFollow(s.mid, Math.min(1, frame.mid), attack, release * 1.1);
    s.treble = smoothFollow(
      s.treble,
      Math.min(1, frame.treble),
      attack * 1.02,
      release * 0.9,
    );
    const beatTarget = Math.min(1, frame.beat + (frame.beatFlag ? 0.12 : 0));
    s.beat = smoothFollow(s.beat, beatTarget, attack * 1.08, release * 0.75);
    s.phase +=
      (0.0052 + s.mid * 0.0008 + frame.bass * 0.0003) * dtScale;

    setDisplay({
      bass: s.bass,
      mid: s.mid,
      treble: s.treble,
      beat: s.beat,
      phase: s.phase,
    });
  });

  return display;
}