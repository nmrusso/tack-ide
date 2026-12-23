import type { ColorScheme } from "@/shared/lib/colorScheme";

/** The app's theme (TECHNICAL.md §3.5 Settings): dark, light, or whatever the OS is in. */
export const THEMES = ["dark", "light", "system"] as const;

export type Theme = (typeof THEMES)[number];

export const DEFAULT_THEME: Theme = "dark";

/** A saved theme; the default when none was saved or it is not one. */
export function parseTheme(saved: unknown): Theme {
  return THEMES.find((theme) => theme === saved) ?? DEFAULT_THEME;
}

/** The color scheme `theme` shows while the OS is in `system`. */
export function schemeOf(theme: Theme, system: ColorScheme): ColorScheme {
  return theme === "system" ? system : theme;
}
