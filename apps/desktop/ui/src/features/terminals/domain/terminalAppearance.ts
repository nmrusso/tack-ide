import type { ITerminalOptions, ITheme } from "@xterm/xterm";
import { PAGE_BACKGROUND, type ColorScheme } from "@/shared/lib/colorScheme";
import { contrast, hexChannels } from "@/shared/lib/contrast";
import type { TerminalAppearance } from "./types";

/** Dark theme matching the app's `--background` / `--foreground` (index.css, `.dark`). */
const DARK_THEME = {
  background: PAGE_BACKGROUND.dark,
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

/**
 * Light theme matching the app's light `--background` / `--foreground` (index.css, `:root`). Programs
 * print every ANSI color as plain text, white and bright white included, so all sixteen read on the
 * background, selected or not (4.5:1): the bright ones are the stronger ones here, and both whites are grays.
 */
const LIGHT_THEME = {
  background: PAGE_BACKGROUND.light,
  foreground: "#0a0a0a",
  cursor: "#0a0a0a",
  cursorAccent: "#ffffff",
  selectionBackground: "#2563eb1f",
  black: "#0a0a0a",
  red: "#cb2020",
  green: "#137a39",
  yellow: "#985b06",
  blue: "#1f5fe6",
  magenta: "#9132e8",
  cyan: "#0d728e",
  white: "#636363",
  brightBlack: "#696969",
  brightRed: "#b91c1c",
  brightGreen: "#166534",
  brightYellow: "#854d0e",
  brightBlue: "#1d4ed8",
  brightMagenta: "#7e22ce",
  brightCyan: "#155e75",
  brightWhite: "#404040",
} as const satisfies ITheme;

/** The app's own terminal colors in each color scheme (which one: `terminalScheme`); the ones the user set win over both. */
export const APP_THEMES = { dark: DARK_THEME, light: LIGHT_THEME } as const satisfies Record<ColorScheme, ITheme>;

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

/** Text at or above this contrast reads (WCAG AA). */
const READS = 4.5;

/**
 * Whose app colors a theme takes for what it leaves unset while the page shows `shown`: that scheme's,
 * unless its text does not read on the background the user set (or the text they set, on its
 * background). Then the scheme that reads best, by contrast. What the user set never changes.
 */
export function terminalScheme(theme: TerminalAppearance["theme"], shown: ColorScheme): ColorScheme {
  const own = theme.background ?? theme.foreground;
  const color = own ? hexChannels(own) : null;
  if (!color) return shown;
  const against = theme.background ? "foreground" : "background";
  const readsIn = (scheme: ColorScheme) => contrast(color, hexChannels(APP_THEMES[scheme][against]) ?? []);
  const other = shown === "dark" ? "light" : "dark";
  return readsIn(shown) >= READS || readsIn(shown) >= readsIn(other) ? shown : other;
}

/** The color a theme gives an ANSI index, else the app's own in `scheme` (`terminalScheme`'s). */
export function paletteColor(theme: TerminalAppearance["theme"], index: number, scheme: ColorScheme): string {
  const own = theme.palette[index];
  if (own) return own;
  const name = ANSI_NAMES[index];
  return name ? APP_THEMES[scheme][name] : standardExtendedColor(index);
}

/** A theme as xterm takes it: the app's colors where the theme has none of its own (`terminalScheme`). */
function xtermTheme(theme: TerminalAppearance["theme"], shown: ColorScheme): ITheme {
  const scheme = terminalScheme(theme, shown);
  const app = APP_THEMES[scheme];
  const result: ITheme = {
    ...app,
    background: theme.background ?? app.background,
    foreground: theme.foreground ?? app.foreground,
    cursor: theme.cursor ?? app.cursor,
    cursorAccent: theme.cursorAccent ?? app.cursorAccent,
    selectionBackground: theme.selectionBackground ?? app.selectionBackground,
    ...(theme.selectionForeground ? { selectionForeground: theme.selectionForeground } : {}),
  };
  ANSI_NAMES.forEach((name, index) => {
    result[name] = paletteColor(theme, index, scheme);
  });
  const extended = Object.keys(theme.palette).some((key) => Number(key) >= 16);
  if (extended) result.extendedAnsi = Array.from({ length: 240 }, (_, i) => paletteColor(theme, i + 16, scheme));
  return result;
}

/**
 * A font-family list that ends in `monospace`, so a font that is not installed falls back to a
 * monospace one, never the browser's proportional default.
 */
export function withMonospaceFallback(fontFamily: string): string {
  return /(^|,)\s*monospace\s*$/i.test(fontFamily) ? fontFamily : `${fontFamily}, monospace`;
}

/** The xterm options an appearance sets while the page shows `scheme` (the rest stay as the factory built them). */
export function xtermOptions(appearance: TerminalAppearance, scheme: ColorScheme): ITerminalOptions {
  return {
    fontFamily: withMonospaceFallback(appearance.fontFamily),
    fontSize: appearance.fontSize,
    cursorStyle: appearance.cursorStyle,
    cursorBlink: appearance.cursorBlink,
    scrollback: appearance.scrollback,
    theme: xtermTheme(appearance.theme, scheme),
    // macOS: Option types characters (`@`, `|`, `[` on many layouts), as in Terminal and iTerm by
    // default, instead of being Meta (Esc+key) for the shell. Linux's Alt is Meta already.
    macOptionIsMeta: false,
  };
}
