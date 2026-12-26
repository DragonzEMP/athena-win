import { convertFileSrc } from "@tauri-apps/api/core";

import type { NowPlaying } from "../types/media";

export function resolveArtworkSrc(np: NowPlaying | null | undefined): string | null {
  if (!np) return null;
  if (np.artworkPath) {
    return convertFileSrc(np.artworkPath);
  }
  return np.artworkUrl ?? null;
}