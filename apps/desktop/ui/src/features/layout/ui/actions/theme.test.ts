import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { preferenceKey } from "@/shared/adapters/localPreferences";
import { onColorSchemeChange, shownColorScheme } from "@/shared/lib/colorScheme";
import { setWindowTheme } from "@/shared/adapters/windowTheme";
import { installFakeSystemColorScheme, type FakeSystemColorScheme } from "@/shared/testing/fakeSystemColorScheme";
import { parseTheme, schemeOf } from "../../domain/theme";
import { useAppearanceStore } from "../stores/appearanceStore";
import { followTheme } from "./theme";

vi.mock("@/shared/adapters/windowTheme", () => ({ setWindowTheme: vi.fn(() => Promise.resolve()) }));

const uiRoot = resolve(import.meta.dirname, "../../../../..");
const KEY = preferenceKey("appearance");

let system: FakeSystemColorScheme;
let stop: () => void = () => undefined;

beforeEach(() => {
  localStorage.clear();
  vi.mocked(setWindowTheme).mockReset().mockResolvedValue(undefined);
  system = installFakeSystemColorScheme("light");
});

afterEach(() => {
  stop();
  stop = () => undefined;
});

const choose = (theme: Parameters<ReturnType<typeof useAppearanceStore.getState>["setTheme"]>[0]) => {
  useAppearanceStore.getState().setTheme(theme);
};

describe("the chosen theme on the page (S19)", () => {
  it("is the `dark` class on <html>: Dark by default, gone at once with Light, back with Dark", () => {
    const changed = vi.fn();
    const stopListening = onColorSchemeChange(changed);
    stop = followTheme();
    expect(document.documentElement).toHaveClass("dark");
    expect(changed).not.toHaveBeenCalled();

    choose("light");
    expect(document.documentElement).not.toHaveClass("dark");
    choose("dark");
    expect(document.documentElement).toHaveClass("dark");
    expect(changed).toHaveBeenCalledTimes(2);
    stopListening();
  });

  it("follows the OS live on System only", () => {
    stop = followTheme();
    system.change("dark");
    system.change("light");
    expect(shownColorScheme()).toBe("dark");

    choose("system");
    expect(shownColorScheme()).toBe("light");
    system.change("dark");
    expect(shownColorScheme()).toBe("dark");
    system.change("light");
    expect(shownColorScheme()).toBe("light");
  });

  it("follows what the app's other window chose (the popped-out diff), and keeps it saved as it was", () => {
    stop = followTheme();
    const saved = JSON.stringify({ version: 1, value: { theme: "light", compactPanelTabs: "on", interfaceSize: 125 } });
    localStorage.setItem(KEY, saved);
    window.dispatchEvent(new StorageEvent("storage", { key: KEY }));

    expect(shownColorScheme()).toBe("light");
    expect(localStorage.getItem(KEY)).toBe(saved);
  });

  it("tells the app what it shows, at the start and on every change, for the window's own color (S20)", () => {
    choose("system");
    stop = followTheme();
    system.change("dark");
    useAppearanceStore.getState().setInterfaceSize(125);
    choose("light");
    expect(vi.mocked(setWindowTheme).mock.calls).toEqual([["light"], ["dark"], ["light"]]);
  });

  it("keeps the page's theme when the window cannot take it", async () => {
    const warned = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(setWindowTheme).mockRejectedValueOnce(new Error("no window"));
    stop = followTheme();
    choose("light");
    await vi.waitFor(() => {
      expect(warned).toHaveBeenCalledOnce();
    });
    expect(shownColorScheme()).toBe("light");
  });

  it("stops following", () => {
    followTheme()();
    choose("light");
    expect(shownColorScheme()).toBe("dark");
    expect(system.listeners()).toBe(0);
  });
});

describe("the first paint (S20)", () => {
  const script = readFileSync(resolve(uiRoot, "public/first-paint-theme.js"), "utf8");
  /** The page as `index.html` starts, with the script its head runs. */
  const firstPaint = () => {
    document.documentElement.className = "dark";
    // eslint-disable-next-line @typescript-eslint/no-implied-eval, @typescript-eslint/no-unsafe-call -- the page's own script, as the browser runs it
    new Function(script)();
    return shownColorScheme();
  };

  it("runs before the page's styles and its module, on a page that starts dark", () => {
    const html = readFileSync(resolve(uiRoot, "index.html"), "utf8");
    const head = html.slice(html.indexOf("<head>"), html.indexOf("</head>"));
    expect(html).toMatch(/<html[^>]*class="dark"/);
    // A plain script: a module, `defer` or `async` would run after the first paint. No inline one: the CSP blocks it.
    expect(head).toContain('<script src="/first-paint-theme.js"></script>');
    expect(html).not.toMatch(/<script(?![^>]*src=)/);
  });

  it.each(["dark", "light"] as const)("has the theme the app then shows, whatever was saved (OS in %s)", (os) => {
    system.change(os);
    const saved = [
      null,
      "not json",
      "null",
      JSON.stringify({ version: 1, value: null }),
      JSON.stringify({ version: 1, value: { compactPanelTabs: "on", interfaceSize: "auto" } }),
      JSON.stringify({ version: 2, value: { theme: "light" } }),
      ...["dark", "light", "system", "sepia"].map((theme) => JSON.stringify({ version: 1, value: { theme } })),
    ];
    for (const entry of saved) {
      if (entry === null) localStorage.removeItem(KEY);
      else localStorage.setItem(KEY, entry);
      const painted = firstPaint();
      // The store takes it as a fresh start does.
      window.dispatchEvent(new StorageEvent("storage", { key: KEY }));
      stop = followTheme();
      window.dispatchEvent(new StorageEvent("storage", { key: KEY }));
      expect(painted, String(entry)).toBe(shownColorScheme());
      expect(painted, String(entry)).toBe(schemeOf(parseTheme(useAppearanceStore.getState().theme), os));
      stop();
    }
  });
});
