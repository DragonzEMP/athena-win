import { useEffect } from "react";

import type { AudioFrame } from "../types/audio";

export { useAudioFrame } from "./AudioFrameContext";

export function useAudioFrameRaf(
  frameRef: React.RefObject<AudioFrame | null>,
  onFrame: (frame: AudioFrame) => void,
) {
  useEffect(() => {
    let id = 0;
    const tick = () => {
      const f = frameRef.current;
      if (f) onFrame(f);
      id = requestAnimationFrame(tick);
    };
    id = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(id);
  }, [frameRef, onFrame]);
}