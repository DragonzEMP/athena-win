import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef } from "react";

import { closeScreensaver } from "../lib/ipc";

const GRACE_MS = 1500;
const DISMISS_MOVE_PX = 20;

export function useScreensaverDismiss() {
  const graceUntil = useRef(0);
  const originRef = useRef<{ x: number; y: number } | null>(null);

  const resetDismissState = useCallback(() => {
    graceUntil.current = performance.now() + GRACE_MS;
    originRef.current = null;
  }, []);

  const dismiss = useCallback(() => {
    void closeScreensaver();
  }, []);

  const onPointerMove = useCallback(
    (clientX: number, clientY: number) => {
      if (originRef.current === null) {
        originRef.current = { x: clientX, y: clientY };
      }
      if (performance.now() < graceUntil.current) {
        return;
      }
      const origin = originRef.current;
      const dx = clientX - origin.x;
      const dy = clientY - origin.y;
      if (Math.hypot(dx, dy) > DISMISS_MOVE_PX) {
        dismiss();
      }
    },
    [dismiss],
  );

  useEffect(() => {
    resetDismissState();

    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        dismiss();
      }
    };

    const onMouse = (e: MouseEvent) => {
      onPointerMove(e.clientX, e.clientY);
    };

    const onPointer = (e: PointerEvent) => {
      onPointerMove(e.clientX, e.clientY);
    };

    window.addEventListener("keydown", onKey, true);
    window.addEventListener("mousemove", onMouse);
    window.addEventListener("pointermove", onPointer);

    const unlistenOpened = listen("screensaver-opened", () => {
      resetDismissState();
    });

    return () => {
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("mousemove", onMouse);
      window.removeEventListener("pointermove", onPointer);
      void unlistenOpened.then((un) => un());
    };
  }, [dismiss, onPointerMove, resetDismissState]);
}