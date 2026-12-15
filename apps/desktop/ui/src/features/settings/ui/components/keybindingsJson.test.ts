import { describe, expect, it } from "vitest";
import { exportKeybindings, parseKeybindingsImport } from "./keybindingsJson";

describe("shortcuts export and import", () => {
  it("exports the overrides, versioned, ids sorted", () => {
    const text = exportKeybindings({ "pane.close": null, "palette.open": "Ctrl+Shift+Y" });

    expect(JSON.parse(text)).toEqual({ version: 1, keybindings: { "palette.open": "Ctrl+Shift+Y", "pane.close": null } });
    expect(text.indexOf("palette.open")).toBeLessThan(text.indexOf("pane.close"));
  });

  it("reads back what it exported, normalizing the combos", () => {
    const parsed = parseKeybindingsImport(
      JSON.stringify({ version: 1, keybindings: { "palette.open": "shift+ctrl+y", "pane.close": null } }),
    );

    expect(parsed).toEqual({
      ok: true,
      keybindings: { "palette.open": "Ctrl+Shift+Y", "pane.close": null },
      skipped: [],
    });
  });

  it("accepts a bare map and skips actions this app does not have", () => {
    expect(parseKeybindingsImport('{"session.new": "Ctrl+Shift+N", "someday.action": "F3"}')).toEqual({
      ok: true,
      keybindings: { "session.new": "Ctrl+Shift+N" },
      skipped: ["someday.action"],
    });
  });

  it("rejects what is not a shortcuts export", () => {
    for (const text of [
      "not json",
      "[]",
      '"Ctrl+K"',
      '{"version": 2, "keybindings": {}}',
      '{"version": 1, "keybindings": []}',
      '{"palette.open": 3}',
      '{"palette.open": "Ctrl+Hyper+K"}',
    ]) {
      expect(parseKeybindingsImport(text), text).toEqual({ ok: false });
    }
  });
});
