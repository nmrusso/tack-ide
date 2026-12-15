import { describe, expect, it } from "vitest";
import { DEFAULT_LANGUAGE, detectOsLanguage, resolveLanguage } from "./index";

// The catalogs themselves are tested where the app assembles them (`app/i18n/i18n.test.ts`).

describe("detectOsLanguage", () => {
  it("picks the first supported language from the OS list", () => {
    expect(detectOsLanguage(["es-AR", "en-US"])).toBe("es");
    expect(detectOsLanguage(["fr-FR", "en-GB"])).toBe("en");
  });

  it("falls back to English when no OS language is supported", () => {
    expect(detectOsLanguage(["fr-FR", "de"])).toBe(DEFAULT_LANGUAGE);
    expect(detectOsLanguage([])).toBe(DEFAULT_LANGUAGE);
  });
});

describe("resolveLanguage", () => {
  it("uses the explicit setting over the OS locale", () => {
    expect(resolveLanguage("es", ["en-US"])).toBe("es");
  });

  it("follows the OS locale when the setting is 'system'", () => {
    expect(resolveLanguage("system", ["es-MX"])).toBe("es");
  });
});
