import { useEffect, useState } from "react";

import { ArtworkWash } from "../../components/ArtworkWash";
import { KineticLyrics } from "../../components/KineticLyrics";
import { NeonEdgeGlow } from "../../components/NeonEdgeGlow";
import { useAccentColor } from "../../hooks/useAccentColor";
import { useAudioReactiveGlow } from "../../hooks/useAudioReactiveGlow";
import { useAudioFrame } from "../../hooks/useAudioFrame";
import { useLyrics } from "../../hooks/useLyrics";
import { useNowPlaying } from "../../hooks/useNowPlaying";
import { useScreensaverDismiss } from "../../hooks/useScreensaverDismiss";
import { useSettings } from "../../hooks/useSettings";
import { resolveArtworkSrc } from "../../lib/artworkUrl";

export function ScreensaverApp() {
  const { settings } = useSettings();
  const { nowPlaying, positionMs } = useNowPlaying();
  const { timeline } = useLyrics();
  const { displayHex } = useAccentColor(nowPlaying?.accentColor);
  const { frameRef } = useAudioFrame();
  const [now, setNow] = useState(() => new Date());
  const reactivity = settings?.glowReactivity ?? 0.7;
  const spectrum = useAudioReactiveGlow(frameRef, reactivity);

  useScreensaverDismiss();

  useEffect(() => {
    const tick = () => setNow(new Date());
    const id = window.setInterval(tick, 1000);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    document.documentElement.style.setProperty(
      "--athena-accent-live",
      displayHex,
    );
  }, [displayHex]);

  const clock24 = settings?.clock24h ?? true;
  const timeStr = now.toLocaleTimeString(undefined, {
    hour: "2-digit",
    minute: "2-digit",
    hour12: !clock24,
  });
  const dateStr = now.toLocaleDateString("en-US", {
    weekday: "short",
    month: "short",
    day: "numeric",
  });

  const manual = settings?.glowColor ?? "#22d3ee";
  const color =
    settings?.autoColorFromArtwork && nowPlaying?.accentColor
      ? displayHex
      : manual;

  const artworkSrc = resolveArtworkSrc(nowPlaying);

  return (
    <div className="athena-screensaver-root relative flex min-h-screen flex-col overflow-hidden bg-[#000000] text-white">
      <ArtworkWash src={artworkSrc} variant="ambient" />

      <NeonEdgeGlow
        spectrum={spectrum}
        colorHex={color}
        intensity={settings?.glowIntensity ?? 0.75}
        thickness={settings?.glowThickness ?? 0.5}
        blurAmt={settings?.glowBlur ?? 0.5}
        reactivity={reactivity}
        rgbMode={settings?.glowRgb ?? false}
      />

      <header className="relative z-10 flex shrink-0 flex-col items-center gap-1 pt-10 sm:pt-12">
        <p className="text-xs font-medium tracking-[0.18em] text-white/32 uppercase">
          {dateStr}
        </p>
        <p className="text-[clamp(2.75rem,8vw,5rem)] font-extralight tabular-nums tracking-tight text-[#d8cdb8]/90">
          {timeStr}
        </p>
      </header>

      <main className="relative z-10 flex min-h-0 flex-1 flex-col items-center justify-center px-6 py-8 sm:px-12">
        <KineticLyrics
          timeline={timeline}
          positionMs={positionMs}
          size="screensaver"
          className="w-full max-w-6xl"
        />
      </main>

      <footer className="relative z-10 shrink-0 pb-8 text-center">
        <p className="text-[10px] font-medium tracking-[0.22em] text-white/22 uppercase">
          Esc or move mouse to exit
        </p>
      </footer>
    </div>
  );
}