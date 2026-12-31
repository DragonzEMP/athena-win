import type { GlowSpectrum } from "../hooks/useAudioReactiveGlow";

export function hexToRgb(hex: string): string {
  const h = hex.replace("#", "");
  if (h.length !== 6) return "34, 211, 238";
  const r = Number.parseInt(h.slice(0, 2), 16);
  const g = Number.parseInt(h.slice(2, 4), 16);
  const b = Number.parseInt(h.slice(4, 6), 16);
  return `${r}, ${g}, ${b}`;
}

function accentRgb(baseRgb: string, phase: number, treble: number): string {
  const [r, g, b] = baseRgb.split(",").map((n) => Number.parseInt(n.trim(), 10));
  const t = Math.max(0, Math.min(1, treble));
  const shift = Math.sin(phase) * 0.14 * t;
  const r2 = Math.round(Math.min(255, r + shift * 60));
  const g2 = Math.round(Math.min(255, g + shift * 30));
  const b2 = Math.round(Math.min(255, b - shift * 22));
  return `${r2}, ${g2}, ${b2}`;
}

const RGB_SAT = 0.92;
const RGB_LIT = 0.56;

function hueToRgbString(hueDeg: number): string {
  const h = ((hueDeg % 360) + 360) % 360;
  const s = RGB_SAT;
  const l = RGB_LIT;
  const c = (n: number) => Math.round(Math.min(255, Math.max(0, n)));
  const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
  const p = 2 * l - q;
  const hk = h / 360;
  const t = [hk + 1 / 3, hk, hk - 1 / 3].map((x) => {
    let v = x;
    if (v < 0) v += 1;
    if (v > 1) v -= 1;
    if (v < 1 / 6) return p + (q - p) * 6 * v;
    if (v < 1 / 2) return q;
    if (v < 2 / 3) return p + (q - p) * (2 / 3 - v) * 6;
    return p;
  });
  return `${c(t[0] * 255)}, ${c(t[1] * 255)}, ${c(t[2] * 255)}`;
}

function rgbPalette(phase: number, treble: number) {
  const spin = (phase * 58 + treble * 6) % 360;
  const top = hueToRgbString(spin);
  const right = hueToRgbString(spin + 90);
  const bottom = hueToRgbString(spin + 180);
  const left = hueToRgbString(spin + 270);
  const accent = hueToRgbString(spin + 45 + Math.sin(phase * 0.35) * 8);
  return { top, right, bottom, left, accent };
}

type NeonEdgeGlowProps = {
  spectrum: GlowSpectrum;
  colorHex: string;
  intensity?: number;
  thickness?: number;
  blurAmt?: number;
  reactivity?: number;
  rgbMode?: boolean;
  className?: string;
};

export function NeonEdgeGlow({
  spectrum,
  colorHex,
  intensity = 0.75,
  thickness = 0.5,
  blurAmt = 0.5,
  reactivity = 0.7,
  rgbMode = false,
  className = "",
}: NeonEdgeGlowProps) {
  const { bass, mid, treble, beat, phase } = spectrum;
  const energy = Math.min(1, bass * 0.4 + mid * 0.22 + beat * 0.38);
  const react = 0.48 + reactivity * 0.52;

  const palette = rgbMode ? rgbPalette(phase, treble) : null;
  const baseRgb = palette ? palette.bottom : hexToRgb(colorHex);
  const accent = palette ? palette.accent : accentRgb(hexToRgb(colorHex), phase, treble);
  const edgeTop = palette?.top ?? accent;
  const edgeBottom = palette?.bottom ?? baseRgb;
  const edgeLeft = palette?.left ?? accent;
  const edgeRight = palette?.right ?? baseRgb;

  const corePx = 2 + thickness * 0.8 + beat * 1.1;
  const coreAlpha = Math.min(
    1,
    (0.55 + energy * 0.35 + beat * 0.25) * intensity * react,
  );
  const coreHot = Math.min(1, (0.65 + beat * 0.35) * intensity);

  const bloomDepth =
    32 + thickness * 140 + blurAmt * 90 + bass * (48 + thickness * 42);
  const bloomAlpha = Math.min(
    0.72,
    (0.04 + energy * 0.22 + mid * 0.08) * intensity * react,
  );
  const bloomHot = Math.min(0.85, (0.06 + beat * 0.28 + bass * 0.12) * intensity);
  const bloomBlur = 6 + blurAmt * 22;
  const travel = (Math.sin(phase * 0.25) + 1) * 0.5;
  const rgbMix = rgbMode ? 1 : 0;

  return (
    <div className={`pointer-events-none absolute inset-0 overflow-hidden ${className}`}>
      {/* Layer 2 — Bloom: soft wide falloff into black */}
      <div
        className="absolute inset-0"
        style={{
          filter: `blur(${bloomBlur}px)`,
          opacity: 0.92,
          background: `
            linear-gradient(to bottom,
              rgba(${rgbMode ? edgeTop : accent}, ${bloomHot * (0.55 + rgbMix * 0.12)}) 0%,
              rgba(${baseRgb}, ${bloomAlpha * 0.35}) ${bloomDepth * 0.08}px,
              rgba(0, 0, 0, 0) ${bloomDepth}px),
            linear-gradient(to top,
              rgba(${rgbMode ? edgeBottom : baseRgb}, ${bloomHot * (0.5 + rgbMix * 0.1)}) 0%,
              rgba(${baseRgb}, ${bloomAlpha * 0.3}) ${bloomDepth * 0.08}px,
              rgba(0, 0, 0, 0) ${bloomDepth * (0.85 + mid * 0.15)}px),
            linear-gradient(to right,
              rgba(${rgbMode ? edgeRight : baseRgb}, ${bloomAlpha * (0.45 + rgbMix * 0.15)}) 0%,
              rgba(0, 0, 0, 0) ${bloomDepth * (0.72 + treble * 0.2)}px),
            linear-gradient(to left,
              rgba(${rgbMode ? edgeLeft : accent}, ${bloomAlpha * (0.4 + rgbMix * 0.12)}) 0%,
              rgba(0, 0, 0, 0) ${bloomDepth * (0.72 + (1 - treble) * 0.18)}px),
            radial-gradient(90% 55% at ${50 + travel * 4}% 0%,
              rgba(${accent}, ${bloomHot * 0.25}) 0%,
              transparent 55%),
            radial-gradient(90% 55% at ${50 - travel * 4}% 100%,
              rgba(${baseRgb}, ${bloomAlpha * 0.22}) 0%,
              transparent 55%)
          `,
        }}
      />

      {/* Layer 1 — Core: crisp inner bezel stroke */}
      <div
        className="absolute inset-0"
        style={{
          boxShadow: rgbMode
            ? `
            inset 0 0 0 ${corePx}px rgba(${edgeTop}, ${coreHot * 0.9}),
            inset 0 0 0 ${Math.max(1, corePx - 0.5)}px rgba(${edgeRight}, ${coreAlpha * 0.85}),
            inset 0 0 ${12 + beat * 28}px rgba(${edgeLeft}, ${beat * coreHot * 0.4}),
            inset 0 0 ${24 + bass * 40}px rgba(${edgeBottom}, ${bloomAlpha * 0.28})
          `
            : `
            inset 0 0 0 ${corePx}px rgba(${accent}, ${coreHot * 0.95}),
            inset 0 0 0 ${Math.max(1, corePx - 0.5)}px rgba(${baseRgb}, ${coreAlpha}),
            inset 0 0 ${12 + beat * 28}px rgba(${accent}, ${beat * coreHot * 0.35}),
            inset 0 0 ${24 + bass * 40}px rgba(${baseRgb}, ${bloomAlpha * 0.2})
          `,
        }}
      />
    </div>
  );
}