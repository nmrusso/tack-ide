import { afterEach, describe, expect, it } from "vitest";
import { legacyField, loadPreference, preferenceKey, savePreference } from "./localPreferences";

afterEach(() => {
  localStorage.clear();
});

describe("localPreferences", () => {
  it("reads back what it saved, under its versioned key", () => {
    savePreference("demo", 2, { a: 1 });
    expect(JSON.parse(localStorage.getItem(preferenceKey("demo")) ?? "null")).toEqual({ version: 2, value: { a: 1 } });
    expect(loadPreference("demo", 2)).toEqual({ a: 1 });
  });

  it("reads nothing from another version or from broken JSON", () => {
    savePreference("demo", 1, "old");
    expect(loadPreference("demo", 2)).toBeNull();
    localStorage.setItem(preferenceKey("demo"), "{not json");
    expect(loadPreference("demo", 1)).toBeNull();
  });

  it("reads an entry saved in an older shape through its legacy reader", () => {
    localStorage.setItem(preferenceKey("demo"), JSON.stringify({ version: 1, layout: { a: 1 } }));
    expect(loadPreference("demo", 1)).toBeNull();
    expect(loadPreference("demo", 1, legacyField(1, "layout"))).toEqual({ a: 1 });
    expect(loadPreference("demo", 1, legacyField(2, "layout"))).toBeNull();
  });

  it("prefers the current shape over the legacy reader", () => {
    savePreference("demo", 1, "now");
    expect(loadPreference("demo", 1, () => "legacy")).toBe("now");
  });
});
