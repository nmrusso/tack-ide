/**
 * The color scheme the page shows: the `dark` class on `<html>` (index.css), there or not. Whoever
 * cannot follow it through CSS (terminals, CodeMirror) reads it and listens here.
 */
export type ColorScheme = "dark" | "light";

/** `--background` of index.css, for what is colored before or outside the page: its window, the terminals. */
export const PAGE_BACKGROUND = { dark: "#0a0a0a", light: "#ffffff" } as const satisfies Record<ColorScheme, string>;

const DARK_CLASS = "dark";
const listeners = new Set<() => void>();

export function shownColorScheme(): ColorScheme {
  return document.documentElement.classList.contains(DARK_CLASS) ? "dark" : "light";
}

/** Shows the page in `scheme` and tells who listens (nothing when it already is). */
export function showColorScheme(scheme: ColorScheme): void {
  if (scheme === shownColorScheme()) return;
  document.documentElement.classList.toggle(DARK_CLASS, scheme === "dark");
  for (const listener of [...listeners]) listener();
}

/** Calls `listener` after every change. Returns the function that stops. */
export function onColorSchemeChange(listener: () => void): () => void {
  // Its own function, so one listener given twice is stopped once at a time.
  const own = () => {
    listener();
  };
  listeners.add(own);
  return () => {
    listeners.delete(own);
  };
}
