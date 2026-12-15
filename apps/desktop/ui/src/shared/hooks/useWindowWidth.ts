import { useSyncExternalStore } from "react";

function subscribe(onChange: () => void): () => void {
  window.addEventListener("resize", onChange);
  return () => {
    window.removeEventListener("resize", onChange);
  };
}

const windowWidth = () => window.innerWidth;

/** The window's inner width in CSS pixels, re-rendering when the window is resized. */
export function useWindowWidth(): number {
  return useSyncExternalStore(subscribe, windowWidth);
}
