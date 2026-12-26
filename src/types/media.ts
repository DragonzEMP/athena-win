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
  artworkPath?: string;
  accentColor?: string;
  durationMs?: number;
  positionMs?: number;
  isPlaying: boolean;
  updatedAt: number;
  canPlayPause?: boolean;
  canSkipNext?: boolean;
  canSkipPrevious?: boolean;
}

export interface MediaStatus {
  smtc: boolean;
  spotify: { connected: boolean };
  ytm: { available: boolean; connected: boolean; error?: string };
  bridge: { clients: number };
}