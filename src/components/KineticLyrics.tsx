import { useMemo } from "react";

import type { LyricLine, LyricTimeline, LyricWord } from "../types/lyrics";

interface KineticLyricsProps {
  timeline: LyricTimeline | null;
  positionMs: number;
  className?: string;
  size?: "player" | "screensaver";
}

const SCREENSAVER_ACTIVE =
  "text-[clamp(3rem,7.5vw,6.25rem)] font-bold leading-[1.18] tracking-[0.04em] text-white drop-shadow-[0_4px_40px_rgba(0,0,0,0.9)]";
const SCREENSAVER_WORD =
  "text-[clamp(2.5rem,6.5vw,5.25rem)] font-bold tracking-[0.035em] leading-[1.18]";
const PLAYER_ACTIVE =
  "text-[clamp(1.75rem,4.5vw,3rem)] font-semibold leading-[1.15] tracking-tight text-white drop-shadow-[0_2px_24px_rgba(0,0,0,0.85)]";
const PLAYER_IDLE =
  "text-[clamp(1rem,2.2vw,1.35rem)] font-medium leading-snug text-white/40";
const PLAYER_WORD =
  "text-[clamp(1.35rem,3.5vw,2.25rem)] font-semibold tracking-tight";

/** Line-level screensaver reveal (unsynced lines only). Word karaoke stays at full opacity. */
const SCREENSAVER_LINE_FADE_MS = 680;
/** Snap word highlight on beat — slow ramps read as ~0.5s lag vs the player. */
const SCREENSAVER_WORD_TRANSITION_MS = 180;

type WordPhase = "past" | "current" | "future";

function wordEffectiveEndMs(
  w: LyricWord,
  index: number,
  words: LyricWord[],
  line: LyricLine,
  nextLine: LyricLine | undefined,
): number {
  if (w.endMs != null && w.endMs > w.startMs) {
    return w.endMs;
  }
  const nextWord = words[index + 1];
  if (nextWord) {
    return nextWord.startMs;
  }
  if (line.endMs != null && line.endMs > w.startMs) {
    return line.endMs;
  }
  if (nextLine) {
    return nextLine.startMs;
  }
  return Number.POSITIVE_INFINITY;
}

function wordPhase(w: LyricWord, positionMs: number, effectiveEndMs: number): WordPhase {
  if (positionMs < w.startMs) return "future";
  if (positionMs >= effectiveEndMs) return "past";
  return "current";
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

  const lineCtx = isSaver ? singing : active;
  const wordLine = lineCtx?.line ?? active?.line;
  const wordList =
    wordLine?.words?.length ? wordLine.words : active?.words?.length ? active.words : undefined;
  const lineIndex = lineCtx?.index ?? active?.index;
  const karaokeLine =
    lineIndex != null ? lines[lineIndex] : wordLine;
  const nextLyricLine =
    lineIndex != null ? lines[lineIndex + 1] : undefined;

  if ((hasWordSync || wordList?.length) && wordList?.length && karaokeLine) {
    const wordClass = isSaver ? SCREENSAVER_WORD : PLAYER_WORD;
    return (
      <p
        className={`flex flex-wrap justify-center text-center ${wordClass} ${className} ${
          isSaver ? "gap-x-5 gap-y-3" : "gap-x-2.5 gap-y-2"
        }`}
        style={isSaver ? { wordSpacing: "0.12em" } : undefined}
      >
        {wordList.map((w, i) => {
          const endMs = wordEffectiveEndMs(w, i, wordList, karaokeLine, nextLyricLine);
          const phase = wordPhase(w, positionMs, endMs);
          const isCurrent = phase === "current";
          const isPast = phase === "past";
          const isFuture = phase === "future";
          const durationMs = isSaver ? SCREENSAVER_WORD_TRANSITION_MS : 450;
          const wordTransition = isSaver
            ? `opacity ${durationMs}ms ease-out, transform ${durationMs}ms ease-out, filter ${Math.min(durationMs, 120)}ms ease-out`
            : `opacity ${durationMs}ms ease-out, transform ${durationMs}ms ease-out, filter ${durationMs}ms ease-out`;
          return (
            <span
              key={`${w.startMs}-${i}`}
              className="ease-out will-change-[opacity,transform,filter]"
              style={{
                transition: wordTransition,
                opacity: isCurrent
                  ? 1
                  : isPast
                    ? isSaver
                      ? 0.88
                      : 0.92
                    : isSaver
                      ? 0
                      : 0.32,
                transform: isCurrent
                  ? "scale(1.06)"
                  : isPast
                    ? "scale(1)"
                    : isFuture
                      ? isSaver
                        ? "scale(0.9)"
                        : "scale(0.92)"
                      : "scale(0.92)",
                filter: isCurrent
                  ? "blur(0px)"
                  : isPast
                    ? "blur(0px)"
                    : isFuture
                      ? `blur(${isSaver ? 3 : 0.5}px)`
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
            transition: `opacity ${SCREENSAVER_LINE_FADE_MS}ms ease-out, transform ${SCREENSAVER_LINE_FADE_MS}ms ease-out, filter ${SCREENSAVER_LINE_FADE_MS}ms ease-out`,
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

function screensaverLineFadeOpacity(positionMs: number, lineStartMs: number): number {
  const elapsed = positionMs - lineStartMs;
  if (elapsed <= 0) return 0;
  if (elapsed >= SCREENSAVER_LINE_FADE_MS) return 1;
  return elapsed / SCREENSAVER_LINE_FADE_MS;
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