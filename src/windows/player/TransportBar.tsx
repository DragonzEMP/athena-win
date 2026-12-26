import type { ReactNode } from "react";

import { mediaNext, mediaPlayPause, mediaPrevious } from "../../lib/ipc";
import type { NowPlaying } from "../../types/media";

interface TransportBarProps {
  nowPlaying: NowPlaying | null;
}

export function TransportBar({ nowPlaying }: TransportBarProps) {
  const canPlay = nowPlaying?.canPlayPause;
  const canNext = nowPlaying?.canSkipNext;
  const canPrev = nowPlaying?.canSkipPrevious;
  if (!canPlay && !canNext && !canPrev) return null;

  return (
    <div className="athena-glass-pill flex items-center justify-center gap-2 px-3 py-1.5">
      <TransportButton disabled={!canPrev} onClick={() => void mediaPrevious()}>
        ⏮
      </TransportButton>
      <TransportButton
        primary
        disabled={!canPlay}
        onClick={() => void mediaPlayPause()}
      >
        {nowPlaying?.isPlaying ? "⏸" : "▶"}
      </TransportButton>
      <TransportButton disabled={!canNext} onClick={() => void mediaNext()}>
        ⏭
      </TransportButton>
    </div>
  );
}

function TransportButton({
  children,
  onClick,
  disabled,
  primary,
}: {
  children: ReactNode;
  onClick: () => void;
  disabled?: boolean;
  primary?: boolean;
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className={`flex items-center justify-center rounded-full transition-colors disabled:opacity-30 ${
        primary
          ? "size-11 bg-white/12 text-lg text-white hover:bg-white/18"
          : "size-9 px-2 text-base text-white/70 hover:text-white"
      }`}
    >
      {children}
    </button>
  );
}