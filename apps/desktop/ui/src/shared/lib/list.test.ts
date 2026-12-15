import { afterEach, describe, expect, it, vi } from "vitest";
import { formatList, pickOption } from "./list";

describe("formatList", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it.each([
    ["en", "conjunction", "Save, Rename, and Close"],
    ["es", "conjunction", "Save, Rename y Close"],
    ["en", "unit", "Save, Rename, Close"],
    ["es", "unit", "Save, Rename, Close"],
  ] as const)("in %s as a %s list", (language, type, text) => {
    expect(formatList(["Save", "Rename", "Close"], language, type)).toBe(text);
  });

  it("is a conjunction by default and leaves one item alone", () => {
    expect(formatList(["a", "b"], "en")).toBe("a and b");
    expect(formatList(["a"], "es")).toBe("a");
    expect(formatList([], "en")).toBe("");
  });

  it("uses Intl.ListFormat", () => {
    const format = vi.spyOn(Intl.ListFormat.prototype, "format");
    formatList(["a", "b"], "es");
    expect(format).toHaveBeenCalledWith(["a", "b"]);
  });
});

describe("pickOption", () => {
  const MODES = ["off", "create", "ask"] as const;

  it("returns the option a value names", () => {
    expect(pickOption(MODES, "ask")).toBe("ask");
  });

  it("rejects a value that is not an option", () => {
    expect(pickOption(MODES, "always")).toBeNull();
    expect(pickOption(MODES, "")).toBeNull();
  });

  it("matches number options by their text", () => {
    expect(pickOption([0, 30, 60] as const, "30")).toBe(30);
    expect(pickOption([0, 30, 60] as const, "31")).toBeNull();
  });
});
