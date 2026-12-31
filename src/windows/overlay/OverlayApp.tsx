import { useRef } from "react";

import { NeonEdgeGlow } from "../../components/NeonEdgeGlow";
import { useAccentColor } from "../../hooks/useAccentColor";
import { useAudioReactiveGlow } from "../../hooks/useAudioReactiveGlow";
import { useAudioFrame } from "../../hooks/useAudioFrame";
import { useNowPlaying } from "../../hooks/useNowPlaying";
import { useSettings } from "../../hooks/useSettings";

export function OverlayApp() {
  const { settings } = useSettings();
  const { nowPlaying } = useNowPlaying();
  const { displayHex } = useAccentColor(nowPlaying?.accentColor);
  const { frameRef } = useAudioFrame();
  const rootRef = useRef<HTMLDivElement>(null);
  const reactivity = settings?.glowReactivity ?? 0.7;
  const spectrum = useAudioReactiveGlow(frameRef, reactivity);

  const manual = settings?.glowColor ?? "#22d3ee";
  const color =
    settings?.autoColorFromArtwork && nowPlaying?.accentColor
      ? displayHex
      : manual;

  return (
    <div ref={rootRef} className="athena-overlay-root pointer-events-none fixed inset-0">
      <NeonEdgeGlow
        spectrum={spectrum}
        colorHex={color}
        intensity={settings?.glowIntensity ?? 0.75}
        thickness={settings?.glowThickness ?? 0.5}
        blurAmt={settings?.glowBlur ?? 0.5}
        reactivity={reactivity}
        rgbMode={settings?.glowRgb ?? false}
      />
    </div>
  );
}