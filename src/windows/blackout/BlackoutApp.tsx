import { NeonEdgeGlow } from "../../components/NeonEdgeGlow";
import { useAccentColor } from "../../hooks/useAccentColor";
import { useAudioReactiveGlow } from "../../hooks/useAudioReactiveGlow";
import { useAudioFrame } from "../../hooks/useAudioFrame";
import { useNowPlaying } from "../../hooks/useNowPlaying";
import { useScreensaverDismiss } from "../../hooks/useScreensaverDismiss";
import { useSettings } from "../../hooks/useSettings";

/** Full-screen black stage + neon bezel for secondary monitors in screensaver "all" mode. */
export function BlackoutApp() {
  const { settings } = useSettings();
  const { nowPlaying } = useNowPlaying();
  const { displayHex } = useAccentColor(nowPlaying?.accentColor);
  const { frameRef } = useAudioFrame();
  const reactivity = settings?.glowReactivity ?? 0.7;
  const spectrum = useAudioReactiveGlow(frameRef, reactivity);

  useScreensaverDismiss();

  const manual = settings?.glowColor ?? "#22d3ee";
  const color =
    settings?.autoColorFromArtwork && nowPlaying?.accentColor
      ? displayHex
      : manual;

  return (
    <div className="fixed inset-0 bg-[#000000]">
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