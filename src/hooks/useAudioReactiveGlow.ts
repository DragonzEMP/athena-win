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

/**
 * Fast attack, slow release smoothing on bass/mid/treble/beat for neon edge glow.
 */
export function useAudioReactiveGlow(
  frameRef: React.RefObject<AudioFrame | null>,
  reactivity = 0.7,
): GlowSpectrum {
  const smoothed = useRef({ ...INITIAL });
  const [display, setDisplay] = useState<GlowSpectrum>(INITIAL);

  useAudioFrameRaf(frameRef, (frame) => {
    const attack = 0.28 + reactivity * 0.35;
    const release = 0.06 + reactivity * 0.05;
    const s = smoothed.current;

    s.bass = smoothFollow(s.bass, Math.min(1, frame.bass), attack, release);
    s.mid = smoothFollow(s.mid, Math.min(1, frame.mid), attack, release * 1.1);
    s.treble = smoothFollow(
      s.treble,
      Math.min(1, frame.treble),
      attack * 1.05,
      release * 1.15,
    );
    const beatTarget = Math.min(1, frame.beat + (frame.beatFlag ? 0.35 : 0));
    s.beat = smoothFollow(s.beat, beatTarget, attack * 1.2, release * 0.85);
    s.phase += 0.0035 + s.mid * 0.014 + frame.bass * 0.006;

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