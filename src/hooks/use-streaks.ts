"use client";

import { useEffect } from "react";

import { streaksStep } from "@/lib/motion";

/** How often to look whether the window is in use again, in milliseconds. */
const AWAY_CHECK = 400;

/**
 * Moves the background. globals.css describes the animation and keeps it paused,
 * and this moves it on in small steps. The browser alone would draw it at the full
 * rate of the screen, which costs much more and looks the same. It rests while
 * another window is in use, which also spares the stream to the phone.
 */
export function useStreaks() {
  useEffect(() => {
    let time = 0;
    let timer = 0;
    const step = () => {
      // Rust sets data-away, see src-tauri/src/focus.rs.
      const away = document.documentElement.hasAttribute("data-away");
      const active = !away && !document.hidden && document.hasFocus();
      timer = window.setTimeout(step, active ? streaksStep : AWAY_CHECK);
      if (!active) return;
      time += streaksStep;
      for (const animation of document.getAnimations()) {
        if (
          animation instanceof CSSAnimation &&
          animation.animationName.startsWith("streaks-")
        ) {
          animation.currentTime = time;
        }
      }
    };
    step();
    return () => window.clearTimeout(timer);
  }, []);
}
