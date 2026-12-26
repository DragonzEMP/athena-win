import { useEffect, useRef, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";

import { decodeAudioFrame } from "../lib/audioFrame";
import type { AudioFrame } from "../types/audio";

const UI_HZ = 10;

export function useAudioFrame() {
  const frameRef = useRef<AudioFrame | null>(null);
  const [display, setDisplay] = useState<AudioFrame | null>(null);
  const lastUi = useRef(0);

  useEffect(() => {
    const channel = new Channel<ArrayBuffer>((data) => {
      const frame = decodeAudioFrame(data);
      if (!frame) return;
      frameRef.current = frame;
      const now = performance.now();
      if (now - lastUi.current > 1000 / UI_HZ) {
        lastUi.current = now;
        setDisplay({ ...frame });
      }
    });

    void invoke("subscribe_audio_frames", { onFrame: channel }).catch(console.error);

    return () => {
      channel.onmessage = () => {};
    };
  }, []);

  return { frameRef, display };
}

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