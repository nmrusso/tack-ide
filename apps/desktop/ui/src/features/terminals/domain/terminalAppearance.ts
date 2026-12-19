import type { ITerminalOptions, ITheme } from "@xterm/xterm";
import type { TerminalAppearance } from "./types";

/** Dark theme matching the app's `--background` / `--foreground` (index.css, `.dark`). */
export const APP_THEME = {
  background: "#0a0a0a",
  foreground: "#fafafa",
  cursor: "#fafafa",
  cursorAccent: "#0a0a0a",
  selectionBackground: "#ffffff33",
  black: "#262626",
  red: "#f87171",
  green: "#4ade80",
  yellow: "#facc15",
  blue: "#60a5fa",
  magenta: "#c084fc",
  cyan: "#22d3ee",
  white: "#d4d4d4",
  brightBlack: "#737373",
  brightRed: "#fca5a5",
  brightGreen: "#86efac",
  brightYellow: "#fde047",
  brightBlue: "#93c5fd",
  brightMagenta: "#d8b4fe",
  brightCyan: "#67e8f9",
  brightWhite: "#fafafa",
} as const satisfies ITheme;

/** The 16 ANSI colors in index order, as xterm names them. */
const ANSI_NAMES = [
  "black",
  "red",
  "green",
  "yellow",
  "blue",
  "magenta",
  "cyan",
  "white",
  "brightBlack",
  "brightRed",
  "brightGreen",
  "brightYellow",
  "brightBlue",
  "brightMagenta",
  "brightCyan",
  "brightWhite",
] as const;

/** What the terminals use until the settings are read (the backend's defaults). */
export const DEFAULT_APPEARANCE: TerminalAppearance = {
  fontFamily:
    '"JetBrains Mono", "Fira Code", "Cascadia Code", "Source Code Pro", "Ubuntu Mono", "DejaVu Sans Mono", Menlo, Consolas, monospace',
  fontSize: 13,
  theme: {
    name: "default",
    background: null,
    foreground: null,
    cursor: null,
    cursorAccent: null,
    selectionBackground: null,
    selectionForeground: null,
    palette: {},
  },
  cursorStyle: "block",
  cursorBlink: true,
  scrollback: 10_000,
};

const hex = (value: number) => value.toString(16).padStart(2, "0");

/** xterm's own color for an extended index (16–231 the 6×6×6 cube, 232–255 the grays). */
function standardExtendedColor(index: number): string {
  if (index >= 232) {
    const level = 8 + (index - 232) * 10;
    return `#${hex(level)}${hex(level)}${hex(level)}`;
  }
  const levels = [0, 95, 135, 175, 215, 255];
  const cube = index - 16;
  const r = levels[Math.floor(cube / 36)] ?? 0;
  const g = levels[Math.floor(cube / 6) % 6] ?? 0;
  const b = levels[cube % 6] ?? 0;
  return `#${hex(r)}${hex(g)}${hex(b)}`;
}

/** The color a theme gives an ANSI index, else the app's own. */
export function paletteColor(theme: TerminalAppearance["theme"], index: number): string {
  const own = theme.palette[index];
  if (own) return own;
  const name = ANSI_NAMES[index];
  return name ? APP_THEME[name] : standardExtendedColor(index);
}

/** A theme as xterm takes it: the app's colors where the theme has none of its own. */
function xtermTheme(theme: TerminalAppearance["theme"]): ITheme {
  const result: ITheme = {
    ...APP_THEME,
    background: theme.background ?? APP_THEME.background,
    foreground: theme.foreground ?? APP_THEME.foreground,
    cursor: theme.cursor ?? APP_THEME.cursor,
    cursorAccent: theme.cursorAccent ?? APP_THEME.cursorAccent,
    selectionBackground: theme.selectionBackground ?? APP_THEME.selectionBackground,
    ...(theme.selectionForeground ? { selectionForeground: theme.selectionForeground } : {}),
  };
  ANSI_NAMES.forEach((name, index) => {
    result[name] = paletteColor(theme, index);
  });
  const extended = Object.keys(theme.palette).some((key) => Number(key) >= 16);
  if (extended) result.extendedAnsi = Array.from({ length: 240 }, (_, i) => paletteColor(theme, i + 16));
  return result;
}

/**
 * A font-family list that ends in `monospace`, so a font that is not installed falls back to a
 * monospace one, never the browser's proportional default.
 */
export function withMonospaceFallback(fontFamily: string): string {
  return /(^|,)\s*monospace\s*$/i.test(fontFamily) ? fontFamily : `${fontFamily}, monospace`;
}

/** The xterm options an appearance sets (the rest stay as the factory built them). */
export function xtermOptions(appearance: TerminalAppearance): ITerminalOptions {
  return {
    fontFamily: withMonospaceFallback(appearance.fontFamily),
    fontSize: appearance.fontSize,
    cursorStyle: appearance.cursorStyle,
    cursorBlink: appearance.cursorBlink,
    scrollback: appearance.scrollback,
    theme: xtermTheme(appearance.theme),
    // macOS: Option types characters (`@`, `|`, `[` on many layouts), as in Terminal and iTerm by
    // default, instead of being Meta (Esc+key) for the shell. Linux's Alt is Meta already.
    macOptionIsMeta: false,
  };
}
