import { describe, expect, it } from "vitest";
import { DEFAULT_THEME, parseTheme, schemeOf, THEMES } from "./theme";

describe("the theme (S19)", () => {
  it("is Dark until another is chosen", () => {
    expect(DEFAULT_THEME).toBe("dark");
    for (const saved of [undefined, null, "sepia", 1]) expect(parseTheme(saved)).toBe("dark");
    for (const theme of THEMES) expect(parseTheme(theme)).toBe(theme);
  });

  it("shows the OS's scheme on System, and its own otherwise", () => {
    for (const system of ["dark", "light"] as const) {
      expect(schemeOf("system", system)).toBe(system);
      expect(schemeOf("dark", system)).toBe("dark");
      expect(schemeOf("light", system)).toBe("light");
    }
  });
});
