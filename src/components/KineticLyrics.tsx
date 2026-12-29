import { useMemo } from "react";

import type { LyricLine, LyricTimeline, LyricWord } from "../types/lyrics";

interface KineticLyricsProps {
  timeline: LyricTimeline | null;
  positionMs: number;
  className?: string;
  size?: "player" | "screensaver";
}

const SCREENSAVER_ACTIVE =
  "text-[clamp(3rem,7.5vw,6.25rem)] font-bold leading-[1.08] tracking-tight text-white drop-shadow-[0_4px_40px_rgba(0,0,0,0.9)]";
const SCREENSAVER_WORD =
  "text-[clamp(2.5rem,6.5vw,5.25rem)] font-bold tracking-tight";
const PLAYER_ACTIVE =
  "text-[clamp(1.75rem,4.5vw,3rem)] font-semibold leading-[1.15] tracking-tight text-white drop-shadow-[0_2px_24px_rgba(0,0,0,0.85)]";
const PLAYER_IDLE =
  "text-[clamp(1rem,2.2vw,1.35rem)] font-medium leading-snug text-white/40";
const PLAYER_WORD =
  "text-[clamp(1.35rem,3.5vw,2.25rem)] font-semibold tracking-tight";

type WordPhase = "past" | "current" | "future";

function wordPhase(w: LyricWord, positionMs: number): WordPhase {
  if (positionMs < w.startMs) return "future";
  if (w.endMs != null && positionMs >= w.endMs) return "past";
  if (positionMs >= w.startMs) return "current";
  return "future";
}

export function KineticLyrics({
  timeline,
  positionMs,
  className = "",
  size = "screensaver",
}: KineticLyricsProps) {
  const lines = timeline?.lines ?? [];
  const hasWordSync = timeline?.hasWordSync ?? false;
  const isSaver = size === "screensaver";

  const active = useMemo(() => findActive(lines, positionMs), [lines, positionMs]);
  const singing = useMemo(() => findSingingLine(lines, positionMs), [lines, positionMs]);

  if (!lines.length) {
    return (
      <p
        className={`text-center font-light text-white/40 ${isSaver ? "text-2xl" : "text-base"} ${className}`}
      >
        No lyrics for this track
      </p>
    );
  }

  if (isSaver && !singing) {
    return null;
  }

  const wordLine = isSaver ? singing?.line : active?.line;
  const wordList = wordLine?.words;

  if (hasWordSync && wordList?.length) {
    const wordClass = isSaver ? SCREENSAVER_WORD : PLAYER_WORD;
    const fadeOpacity = isSaver
      ? screensaverLineFadeOpacity(positionMs, singing!.line.startMs)
      : 1;
    return (
      <p
        className={`flex flex-wrap justify-center gap-x-2.5 gap-y-2 text-center ${wordClass} ${className}`}
        style={
          isSaver
            ? {
                opacity: fadeOpacity,
                transition: "opacity 680ms ease-out",
              }
            : undefined
        }
      >
        {wordList.map((w, i) => {
          const phase = wordPhase(w, positionMs);
          const isCurrent = phase === "current";
          const isPast = phase === "past";
          const durationMs = isSaver ? 520 : 450;
          return (
            <span
              key={`${w.startMs}-${i}`}
              className="ease-out will-change-[opacity,transform,filter]"
              style={{
                transition: `opacity ${durationMs}ms ease-out, transform ${durationMs}ms ease-out, filter ${durationMs}ms ease-out`,
                opacity: isCurrent ? 1 : isPast ? (isSaver ? 0.88 : 0.92) : isSaver ? 0.22 : 0.32,
                transform: isCurrent
                  ? "scale(1.06)"
                  : isPast
                    ? "scale(1)"
                    : "scale(0.92)",
                filter: isCurrent
                  ? "blur(0px)"
                  : isPast
                    ? "blur(0px)"
                    : `blur(${isSaver ? 2.5 : 0.5}px)`,
                color: isCurrent
                  ? "#ffffff"
                  : isPast
                    ? "rgba(255,255,255,0.85)"
                    : undefined,
                textShadow: isCurrent
                  ? `0 0 56px color-mix(in oklch, var(--athena-accent-live), transparent 30%), 0 2px 32px rgba(0,0,0,0.95)`
                  : isPast
                    ? "0 1px 14px rgba(0,0,0,0.55)"
                    : "none",
              }}
            >
              {w.text}
            </span>
          );
        })}
      </p>
    );
  }

  if (isSaver && singing) {
    const fadeOpacity = screensaverLineFadeOpacity(positionMs, singing.line.startMs);
    return (
      <div className={`flex flex-col items-center text-center ${className}`}>
        <p
          className={`ease-out ${SCREENSAVER_ACTIVE}`}
          style={{
            opacity: fadeOpacity,
            transition: "opacity 680ms ease-out, transform 680ms ease-out, filter 680ms ease-out",
            transform: "translateY(0) scale(1)",
            filter: "blur(0px)",
          }}
        >
          {singing.line.text}
        </p>
      </div>
    );
  }

  const idx = active?.index ?? 0;
  const windowLines = lines.slice(Math.max(0, idx - 1), idx + 2);

  return (
    <div
      className={`flex flex-col items-center text-center gap-5 ${className}`}
    >
      {windowLines.map((line) => {
        const isActive = line.startMs === active?.line.startMs;
        const activeClass = PLAYER_ACTIVE;
        const idleClass = PLAYER_IDLE;
        const transitionMs = 700;
        return (
          <p
            key={line.startMs}
            className={`ease-out ${isActive ? activeClass : idleClass}`}
            style={{
              transition: `opacity ${transitionMs}ms ease-out, transform ${transitionMs}ms ease-out, filter ${transitionMs}ms ease-out`,
              opacity: isActive ? 1 : 0.38,
              transform: isActive
                ? "translateY(0) scale(1)"
                : "translateY(8px) scale(0.94)",
              filter: isActive ? "blur(0px)" : "blur(1.5px)",
            }}
          >
            {line.text}
          </p>
        );
      })}
    </div>
  );
}

const SCREENSAVER_FADE_MS = 680;

function screensaverLineFadeOpacity(positionMs: number, lineStartMs: number): number {
  const elapsed = positionMs - lineStartMs;
  if (elapsed <= 0) return 0;
  if (elapsed >= SCREENSAVER_FADE_MS) return 1;
  return elapsed / SCREENSAVER_FADE_MS;
}

function lineEffectiveEnd(line: LyricLine, next: LyricLine | undefined): number {
  if (line.endMs != null && line.endMs > line.startMs) {
    return line.endMs;
  }
  if (next) {
    return next.startMs;
  }
  return Number.POSITIVE_INFINITY;
}

/** Line actively being sung, or null during intro / instrumental gaps. */
function findSingingLine(
  lines: LyricLine[],
  positionMs: number,
): { index: number; line: LyricLine } | null {
  if (!lines.length) return null;
  if (positionMs < lines[0].startMs) return null;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const end = lineEffectiveEnd(line, lines[i + 1]);
    if (positionMs >= line.startMs && positionMs < end) {
      return { index: i, line };
    }
  }
  return null;
}

function findActive(
  lines: LyricLine[],
  positionMs: number,
): { index: number; line: LyricLine; words?: LyricLine["words"] } | null {
  if (!lines.length) return null;
  let idx = 0;
  for (let i = 0; i < lines.length; i++) {
    if (lines[i].startMs <= positionMs) idx = i;
    else break;
  }
  const line = lines[idx];
  return { index: idx, line, words: line.words ?? undefined };
}