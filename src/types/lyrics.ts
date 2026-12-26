export type LyricsSource = "lrclib" | "lrc" | "plain";

export interface LyricWord {
  text: string;
  startMs: number;
  endMs?: number;
}

export interface LyricLine {
  text: string;
  startMs: number;
  endMs?: number;
  words?: LyricWord[];
}

export interface LyricTimeline {
  source: LyricsSource;
  hasWordSync: boolean;
  lines: LyricLine[];
}