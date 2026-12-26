import { useCallback, useEffect, useId, useRef, useState } from "react";

const NEON_SWATCHES = [
  "#22d3ee",
  "#a855f7",
  "#f472b6",
  "#4ade80",
  "#fbbf24",
  "#60a5fa",
] as const;

const WHEEL_SIZE = 148;
const HUE_SAT = 0.88;
const HUE_LIT = 0.54;

export function hexToHsl(hex: string): { h: number; s: number; l: number } {
  const h = hex.replace("#", "");
  if (h.length !== 6) return { h: 190, s: HUE_SAT, l: HUE_LIT };
  const r = Number.parseInt(h.slice(0, 2), 16) / 255;
  const g = Number.parseInt(h.slice(2, 4), 16) / 255;
  const b = Number.parseInt(h.slice(4, 6), 16) / 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const l = (max + min) / 2;
  if (max === min) return { h: 0, s: 0, l };
  const d = max - min;
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
  let hue = 0;
  if (max === r) hue = ((g - b) / d + (g < b ? 6 : 0)) / 6;
  else if (max === g) hue = ((b - r) / d + 2) / 6;
  else hue = ((r - g) / d + 4) / 6;
  return { h: hue * 360, s, l };
}

export function hslToHex(h: number, s: number, l: number): string {
  const c = (n: number) =>
    Math.round(Math.min(255, Math.max(0, n)))
      .toString(16)
      .padStart(2, "0");
  h = ((h % 360) + 360) % 360;
  if (s === 0) {
    const v = Math.round(l * 255);
    return `#${c(v)}${c(v)}${c(v)}`;
  }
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
  return `#${c(t[0] * 255)}${c(t[1] * 255)}${c(t[2] * 255)}`;
}

function hueFromPointer(clientX: number, clientY: number, rect: DOMRect): number | null {
  const cx = rect.left + rect.width / 2;
  const cy = rect.top + rect.height / 2;
  const dx = clientX - cx;
  const dy = clientY - cy;
  const dist = Math.hypot(dx, dy);
  const inner = rect.width * 0.34;
  const outer = rect.width * 0.5;
  if (dist < inner || dist > outer) return null;
  let angle = (Math.atan2(dy, dx) * 180) / Math.PI + 90;
  if (angle < 0) angle += 360;
  return angle;
}

interface GlowColorPickerProps {
  value: string;
  disabled?: boolean;
  onChange: (hex: string) => void;
}

export function GlowColorPicker({ value, disabled, onChange }: GlowColorPickerProps) {
  const wheelRef = useRef<HTMLDivElement>(null);
  const dragging = useRef(false);
  const [hue, setHue] = useState(() => hexToHsl(value).h);
  const labelId = useId();

  useEffect(() => {
    setHue(hexToHsl(value).h);
  }, [value]);

  const applyHue = useCallback(
    (h: number) => {
      setHue(h);
      onChange(hslToHex(h, HUE_SAT, HUE_LIT));
    },
    [onChange],
  );

  const pickAt = useCallback(
    (clientX: number, clientY: number) => {
      const el = wheelRef.current;
      if (!el || disabled) return;
      const rect = el.getBoundingClientRect();
      const h = hueFromPointer(clientX, clientY, rect);
      if (h != null) applyHue(h);
    },
    [applyHue, disabled],
  );

  useEffect(() => {
    const onMove = (e: PointerEvent) => {
      if (!dragging.current) return;
      pickAt(e.clientX, e.clientY);
    };
    const onUp = () => {
      dragging.current = false;
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    return () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
    };
  }, [pickAt]);

  const thumbRad = ((hue - 90) * Math.PI) / 180;
  const thumbR = WHEEL_SIZE * 0.42;
  const thumbX = WHEEL_SIZE / 2 + Math.cos(thumbRad) * thumbR - 6;
  const thumbY = WHEEL_SIZE / 2 + Math.sin(thumbRad) * thumbR - 6;

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <span id={labelId} className="text-[11px] tracking-wide text-white/45 uppercase">
          Glow color
        </span>
        <span className="font-mono text-[10px] text-white/35">{value}</span>
      </div>

      <div
        className={`relative mx-auto ${disabled ? "pointer-events-none opacity-35" : ""}`}
        style={{ width: WHEEL_SIZE, height: WHEEL_SIZE }}
      >
        <div
          ref={wheelRef}
          role="slider"
          aria-labelledby={labelId}
          aria-valuemin={0}
          aria-valuemax={360}
          aria-valuenow={Math.round(hue)}
          aria-disabled={disabled}
          className="relative size-full cursor-crosshair rounded-full"
          style={{
            background: `conic-gradient(from 0deg, 
              hsl(0, ${HUE_SAT * 100}%, ${HUE_LIT * 100}%),
              hsl(60, ${HUE_SAT * 100}%, ${HUE_LIT * 100}%),
              hsl(120, ${HUE_SAT * 100}%, ${HUE_LIT * 100}%),
              hsl(180, ${HUE_SAT * 100}%, ${HUE_LIT * 100}%),
              hsl(240, ${HUE_SAT * 100}%, ${HUE_LIT * 100}%),
              hsl(300, ${HUE_SAT * 100}%, ${HUE_LIT * 100}%),
              hsl(360, ${HUE_SAT * 100}%, ${HUE_LIT * 100}%))`,
            WebkitMask:
              "radial-gradient(farthest-side, transparent calc(50% - 14px), #000 calc(50% - 13px))",
            mask: "radial-gradient(farthest-side, transparent calc(50% - 14px), #000 calc(50% - 13px))",
          }}
          onPointerDown={(e) => {
            if (disabled) return;
            dragging.current = true;
            pickAt(e.clientX, e.clientY);
          }}
        />
        <div
          className="pointer-events-none absolute inset-0 flex items-center justify-center"
          aria-hidden
        >
          <div
            className="rounded-full border border-white/15 shadow-inner"
            style={{
              width: WHEEL_SIZE * 0.62,
              height: WHEEL_SIZE * 0.62,
              background: `radial-gradient(circle at 35% 30%, ${value}, oklch(0.12 0.02 265))`,
              boxShadow: `0 0 28px ${value}55`,
            }}
          />
        </div>
        <div
          className="pointer-events-none absolute size-3 rounded-full border-2 border-white/90 shadow-[0_0_8px_rgba(0,0,0,0.8)]"
          style={{
            left: thumbX,
            top: thumbY,
            backgroundColor: hslToHex(hue, HUE_SAT, HUE_LIT),
          }}
          aria-hidden
        />
      </div>

      <div className="flex flex-wrap justify-center gap-2">
        {NEON_SWATCHES.map((hex) => {
          const active = value.toLowerCase() === hex.toLowerCase();
          return (
            <button
              key={hex}
              type="button"
              disabled={disabled}
              title={hex}
              onClick={() => onChange(hex)}
              className={`size-7 rounded-full border transition-transform hover:scale-110 disabled:opacity-40 ${
                active ? "border-white/90 ring-2 ring-white/25" : "border-white/20"
              }`}
              style={{
                backgroundColor: hex,
                boxShadow: active ? `0 0 16px ${hex}88` : undefined,
              }}
            />
          );
        })}
      </div>
    </div>
  );
}