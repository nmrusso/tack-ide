import { afterEach, describe, expect, it, vi } from "vitest";
import { carryOverLegacyPreferences } from "./legacyPreferences";

// Preferences saved under the app's old name (S8 of the rename): carried over once to the new prefix.
const OLD = "ai-sessions-ide.";
const NEW = "tack-ide.";

afterEach(() => {
  localStorage.clear();
});

const keys = () => Array.from({ length: localStorage.length }, (_, i) => localStorage.key(i)).sort();

describe("carryOverLegacyPreferences", () => {
  it("copies every old key to the new prefix and removes the old ones", () => {
    localStorage.setItem(`${OLD}panelLayout`, '{"version":1,"value":{"a":1}}');
    localStorage.setItem(`${OLD}paneLayout./work/alpha`, '{"version":1,"value":"grid"}');
    localStorage.setItem("unrelated", "kept");

    carryOverLegacyPreferences(localStorage, NEW);

    expect(localStorage.getItem(`${NEW}panelLayout`)).toBe('{"version":1,"value":{"a":1}}');
    expect(localStorage.getItem(`${NEW}paneLayout./work/alpha`)).toBe('{"version":1,"value":"grid"}');
    expect(keys()).toEqual([`${NEW}paneLayout./work/alpha`, `${NEW}panelLayout`, "unrelated"]);
  });

  it("never overwrites a key already saved under the new prefix", () => {
    localStorage.setItem(`${OLD}appearance`, "old");
    localStorage.setItem(`${NEW}appearance`, "new");

    carryOverLegacyPreferences(localStorage, NEW);

    expect(localStorage.getItem(`${NEW}appearance`)).toBe("new");
  });

  it("is idempotent", () => {
    localStorage.setItem(`${OLD}diffWrap`, "true");

    carryOverLegacyPreferences(localStorage, NEW);
    const once = keys().map((key) => [key, localStorage.getItem(key ?? "")]);
    carryOverLegacyPreferences(localStorage, NEW);

    expect(keys().map((key) => [key, localStorage.getItem(key ?? "")])).toEqual(once);
    expect(localStorage.getItem(`${NEW}diffWrap`)).toBe("true");
  });

  it("keeps an old key it could not copy", () => {
    localStorage.setItem(`${OLD}appearance`, "old");
    const full = {
      length: localStorage.length,
      key: (i: number) => localStorage.key(i),
      getItem: (key: string) => localStorage.getItem(key),
      setItem: () => {
        throw new DOMException("full", "QuotaExceededError");
      },
      removeItem: (key: string) => {
        localStorage.removeItem(key);
      },
      clear: () => {
        localStorage.clear();
      },
    } satisfies Storage;

    carryOverLegacyPreferences(full, NEW);

    expect(localStorage.getItem(`${OLD}appearance`)).toBe("old");
    expect(localStorage.getItem(`${NEW}appearance`)).toBeNull();
  });

  it("runs before the first preference is read", async () => {
    localStorage.setItem(`${OLD}appearance`, JSON.stringify({ version: 1, value: { compactPanelTabs: true } }));

    // A fresh load of the module, as at app start.
    vi.resetModules();
    const { loadPreference, preferenceKey } = await import("./localPreferences");

    expect(preferenceKey("appearance")).toBe(`${NEW}appearance`);
    expect(loadPreference("appearance", 1)).toEqual({ compactPanelTabs: true });
    expect(localStorage.getItem(`${OLD}appearance`)).toBeNull();
  });

  it("runs before the first preference is saved", async () => {
    localStorage.setItem(`${OLD}appearance`, "old");

    vi.resetModules();
    const { savePreference } = await import("./localPreferences");
    savePreference("diffWrap", 1, true);

    expect(localStorage.getItem(`${NEW}appearance`)).toBe("old");
  });
});
