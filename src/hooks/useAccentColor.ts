import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";

import { useSettings } from "./useSettings";

const LERP_MS = 800;

function hexToRgb(hex: string): [number, number, number] {
  const h = hex.replace("#", "");
  if (h.length !== 6) return [34, 211, 238];
  return [
    Number.parseInt(h.slice(0, 2), 16),
    Number.parseInt(h.slice(2, 4), 16),
    Number.parseInt(h.slice(4, 6), 16),
  ];
}

function rgbToHex(r: number, g: number, b: number): string {
  const c = (n: number) => Math.round(n).toString(16).padStart(2, "0");
  return `#${c(r)}${c(g)}${c(b)}`;
}

export function useAccentColor(accentHex?: string | null) {
  const { settings } = useSettings();
  const manual = settings?.glowColor ?? "#22d3ee";
  const target =
    settings?.autoColorFromArtwork && accentHex ? accentHex : manual;
  const [displayHex, setDisplayHex] = useState(target);
  const from = useRef(hexToRgb(target));
  const to = useRef(hexToRgb(target));
  const start = useRef(0);

  useEffect(() => {
    const listenAccent = listen<{ hex: string }>("accent-changed", (e) => {
      if (settings?.autoColorFromArtwork) {
        to.current = hexToRgb(e.payload.hex);
        from.current = hexToRgb(displayHex);
        start.current = performance.now();
      }
    });
    return () => {
      void listenAccent.then((f) => f());
    };
  }, [displayHex, settings?.autoColorFromArtwork]);

  useEffect(() => {
    to.current = hexToRgb(target);
    from.current = hexToRgb(displayHex);
    start.current = performance.now();
  }, [target]);

  useEffect(() => {
    let id = 0;
    const tick = (t: number) => {
      if (start.current > 0) {
        const p = Math.min(1, (t - start.current) / LERP_MS);
        const [fr, fg, fb] = from.current;
        const [tr, tg, tb] = to.current;
        const r = fr + (tr - fr) * p;
        const g = fg + (tg - fg) * p;
        const b = fb + (tb - fb) * p;
        setDisplayHex(rgbToHex(r, g, b));
        if (p >= 1) start.current = 0;
      }
      id = requestAnimationFrame(tick);
    };
    id = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(id);
  }, []);

  return { displayHex, rgbString: hexToRgb(displayHex).join(", ") };
}