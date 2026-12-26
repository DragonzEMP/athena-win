import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { Channel, invoke } from "@tauri-apps/api/core";

import { decodeAudioFrame } from "../lib/audioFrame";
import type { AudioFrame } from "../types/audio";

const UI_HZ = 10;
const STALL_MS = 2000;

interface AudioFrameContextValue {
  frameRef: React.RefObject<AudioFrame | null>;
  display: AudioFrame | null;
}

const AudioFrameContext = createContext<AudioFrameContextValue | null>(null);

/**
 * One Channel subscription per window — child components must not call subscribe again.
 */
export function AudioFrameProvider({ children }: { children: ReactNode }) {
  const frameRef = useRef<AudioFrame | null>(null);
  const [display, setDisplay] = useState<AudioFrame | null>(null);
  const lastUi = useRef(0);
  const lastFrameAt = useRef(performance.now());
  const lastSeq = useRef(-1);
  const channelRef = useRef<Channel<ArrayBuffer> | null>(null);
  const subscribing = useRef(false);

  const teardownChannel = useCallback(() => {
    if (channelRef.current) {
      channelRef.current.onmessage = () => {};
      channelRef.current = null;
    }
  }, []);

  const subscribe = useCallback(async () => {
    if (subscribing.current) return;
    subscribing.current = true;
    try {
      teardownChannel();
      const channel = new Channel<ArrayBuffer>((data) => {
        const frame = decodeAudioFrame(data);
        if (!frame) return;
        frameRef.current = frame;
        lastFrameAt.current = performance.now();
        lastSeq.current = frame.seq;
        const now = performance.now();
        if (now - lastUi.current > 1000 / UI_HZ) {
          lastUi.current = now;
          setDisplay({ ...frame });
        }
      });
      channelRef.current = channel;
      await invoke("subscribe_audio_frames", { onFrame: channel });
    } catch (e) {
      console.warn("[athena:audio] subscribe_audio_frames failed:", e);
    } finally {
      subscribing.current = false;
    }
  }, [teardownChannel]);

  const resubscribe = useCallback(async () => {
    console.warn("[athena:audio] re-subscribing audio frames");
    try {
      await invoke("unsubscribe_audio_frames");
    } catch (e) {
      console.warn("[athena:audio] unsubscribe before resubscribe failed:", e);
    }
    await subscribe();
  }, [subscribe]);

  useEffect(() => {
    void subscribe();
    return () => {
      teardownChannel();
      void invoke("unsubscribe_audio_frames").catch((e) => {
        console.warn("[athena:audio] unsubscribe on unmount failed:", e);
      });
    };
  }, [subscribe, teardownChannel]);

  useEffect(() => {
    const onVisible = () => {
      if (document.visibilityState === "visible") {
        void resubscribe();
      }
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => document.removeEventListener("visibilitychange", onVisible);
  }, [resubscribe]);

  useEffect(() => {
    const id = window.setInterval(() => {
      if (document.visibilityState !== "visible") return;
      const idle = performance.now() - lastFrameAt.current;
      if (idle > STALL_MS) {
        console.warn(
          `[athena:audio] no frames for ${Math.round(idle)}ms (last seq=${lastSeq.current})`,
        );
        void resubscribe();
        lastFrameAt.current = performance.now();
      }
    }, 1000);
    return () => window.clearInterval(id);
  }, [resubscribe]);

  const value = useMemo(
    () => ({ frameRef, display }),
    [display],
  );

  return (
    <AudioFrameContext.Provider value={value}>{children}</AudioFrameContext.Provider>
  );
}

export function useAudioFrame() {
  const ctx = useContext(AudioFrameContext);
  if (!ctx) {
    throw new Error("useAudioFrame must be used within AudioFrameProvider");
  }
  return ctx;
}