export type MediaSource =
  | "none"
  | "spotify"
  | "youtube"
  | "ytmusic"
  | "system";

export interface NowPlaying {
  source: MediaSource;
  trackId?: string;
  title?: string;
  artist?: string;
  album?: string;
  artworkUrl?: string;
  durationMs?: number;
  positionMs?: number;
  isPlaying: boolean;
  updatedAt: number;
}