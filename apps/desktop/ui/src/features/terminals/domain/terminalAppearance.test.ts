import { describe, expect, it } from "vitest";
import { contrast, srgbOf, tint } from "@/shared/testing/contrast";
import { APP_THEMES, DEFAULT_APPEARANCE, paletteColor, terminalScheme, xtermOptions } from "./terminalAppearance";

const themeOf = (scheme: "dark" | "light", theme = DEFAULT_APPEARANCE.theme) =>
  xtermOptions({ ...DEFAULT_APPEARANCE, theme }, scheme).theme;

describe("the terminals' own colors (S21)", () => {
  const ansi = Array.from({ length: 16 }, (_, index) => index);

  it.each(ansi)("in light, ANSI color %i reads as text on the background (4.5:1)", (index) => {
    const color = paletteColor(DEFAULT_APPEARANCE.theme, index, "light");
    expect(contrast(srgbOf(color), srgbOf(APP_THEMES.light.background)), color).toBeGreaterThanOrEqual(4.5);
  });

  it.each(ansi)("in light, ANSI color %i still reads while it is selected (4.5:1)", (index) => {
    const { background, selectionBackground } = APP_THEMES.light;
    const alpha = parseInt(selectionBackground.slice(7), 16) / 255;
    const selected = tint(srgbOf(selectionBackground.slice(0, 7)), alpha, srgbOf(background));
    const color = paletteColor(DEFAULT_APPEARANCE.theme, index, "light");
    expect(contrast(srgbOf(color), selected), color).toBeGreaterThanOrEqual(4.5);
  });

  it("in light, black text reads on a bar of any normal color but black (3:1), as status bars print it", () => {
    for (const index of [1, 2, 3, 4, 5, 6]) {
      const bar = paletteColor(DEFAULT_APPEARANCE.theme, index, "light");
      expect(contrast(srgbOf(APP_THEMES.light.black), srgbOf(bar)), bar).toBeGreaterThanOrEqual(3);
    }
  });

  it("has the page's background and text in each scheme", () => {
    expect(themeOf("dark")).toMatchObject({ background: "#0a0a0a", foreground: "#fafafa" });
    expect(themeOf("light")).toMatchObject({ background: "#ffffff", foreground: "#0a0a0a", cursor: "#0a0a0a" });
  });

  it("gives way to the colors the user set, in both schemes", () => {
    const own = { ...DEFAULT_APPEARANCE.theme, name: "mine", background: "#282a36", cursor: "#ff79c6", palette: { 1: "#ff5555", 15: "#ffffff" } };
    for (const scheme of ["dark", "light"] as const) {
      expect(themeOf(scheme, own)).toMatchObject({ background: "#282a36", cursor: "#ff79c6", red: "#ff5555", brightWhite: "#ffffff" });
      expect(themeOf(scheme, own)?.green).toBe(APP_THEMES.dark.green);
    }
  });
});

describe("the colors the user did not set, next to the ones they did (S22)", () => {
  const none = DEFAULT_APPEARANCE.theme;
  const schemes = ["dark", "light"] as const;

  it.each([
    ["#282a36", "dark"],
    ["#282a36cc", "dark"],
    ["#fdf6e3", "light"],
  ] as const)("on the background %s alone, takes the rest from the %s colors in both themes", (background, reads) => {
    const app = APP_THEMES[reads];
    for (const shown of schemes) {
      expect(themeOf(shown, { ...none, background })).toEqual({ ...app, background });
      expect(contrast(srgbOf(app.foreground), srgbOf(background.slice(0, 7)))).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each([
    ["#f8f8f2", "dark"],
    ["#002b36", "light"],
  ] as const)("for the text %s alone, takes the background and the rest from the %s colors in both themes", (foreground, reads) => {
    for (const shown of schemes) {
      expect(themeOf(shown, { ...none, foreground })).toEqual({ ...APP_THEMES[reads], foreground });
    }
  });

  it("keeps the shown theme's colors while they read on the one that was set", () => {
    // A middle gray: the dark text reads on it, so nothing changes in light.
    expect(terminalScheme({ ...none, background: "#8a8a8a" }, "light")).toBe("light");
    expect(terminalScheme({ ...none, background: "#101820" }, "dark")).toBe("dark");
    expect(terminalScheme({ ...none, foreground: "#6b6b6b" }, "light")).toBe("light");
    expect(terminalScheme({ ...none, foreground: "#999999" }, "dark")).toBe("dark");
  });

  it("never changes a color the user set, readable or not; the 16 colors follow the background", () => {
    const both = { ...none, background: "#282a36", foreground: "#333333", cursor: "#444444", palette: { 1: "#222222" } };
    for (const shown of schemes) {
      expect(themeOf(shown, both)).toEqual({ ...APP_THEMES.dark, background: "#282a36", foreground: "#333333", cursor: "#444444", red: "#222222" });
    }
  });

  it("follows the shown theme when neither was set", () => {
    for (const shown of schemes) {
      expect(terminalScheme({ ...none, cursor: "#ff79c6", palette: { 1: "#ff5555" } }, shown)).toBe(shown);
    }
  });
});
