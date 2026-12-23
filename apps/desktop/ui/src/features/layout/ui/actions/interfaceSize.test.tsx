import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { preferenceKey } from "@/shared/adapters/localPreferences";
import * as zoom from "@/shared/adapters/webviewZoom";
import * as monitors from "@/shared/adapters/windowMonitor";
import { dispatchShortcut, formatShortcut, resetShortcutHandlers, runShortcut, setKeyPlatform } from "@/shared/shortcuts";
import { useInterfaceSizeShortcuts } from "../hooks/useInterfaceSizeShortcuts";
import { useAppearanceStore } from "../stores/appearanceStore";
import { useInterfaceSizeStore } from "../stores/interfaceSizeStore";
import { followInterfaceSize } from "./interfaceSize";

vi.mock("@/shared/adapters/webviewZoom");
vi.mock("@/shared/adapters/windowMonitor");

const LAPTOP = { height: 1080, scaleFactor: 1 };
const QHD = { height: 1440, scaleFactor: 1 };
const UHD = { height: 2160, scaleFactor: 1 };

let monitorMayHaveChanged: () => void = () => undefined;
let stop: () => void = () => undefined;

const choose = (size: Parameters<ReturnType<typeof useAppearanceStore.getState>["setInterfaceSize"]>[0]) => {
  useAppearanceStore.getState().setInterfaceSize(size);
};
const zooms = () => vi.mocked(zoom.setWebviewZoom).mock.calls.map(([factor]) => factor);
const saved = (): unknown => JSON.parse(localStorage.getItem(preferenceKey("appearance")) ?? "null");

/** Another window of the app saves the Appearance preferences (this one hears of it). */
function savedElsewhere(value: unknown) {
  localStorage.setItem(preferenceKey("appearance"), JSON.stringify({ version: 1, value }));
  window.dispatchEvent(new StorageEvent("storage", { key: preferenceKey("appearance") }));
}

async function start() {
  stop = await followInterfaceSize();
}

beforeEach(() => {
  vi.useFakeTimers();
  localStorage.clear();
  resetShortcutHandlers();
  vi.mocked(zoom.setWebviewZoom).mockReset().mockResolvedValue(undefined);
  vi.mocked(monitors.readWindowMonitor).mockReset().mockResolvedValue(LAPTOP);
  vi.mocked(monitors.onWindowMonitorChange)
    .mockReset()
    .mockImplementation((listener) => {
      monitorMayHaveChanged = listener;
      return Promise.resolve(() => undefined);
    });
});

afterEach(() => {
  stop();
  vi.useRealTimers();
});

describe("the interface size of a window", () => {
  it("applies the chosen size before it resolves, and every new choice at once (S1, S2)", async () => {
    choose(150);
    await start();
    expect(zooms()).toEqual([1.5]);
    expect(useInterfaceSizeStore.getState().shown).toBe(150);

    choose(80);
    await vi.advanceTimersByTimeAsync(0);
    expect(zooms()).toEqual([1.5, 0.8]);
    expect(useInterfaceSizeStore.getState().shown).toBe(80);
    expect(saved()).toMatchObject({ version: 1, value: { interfaceSize: 80 } });
  });

  it("takes the size chosen in the app's other window, without saving it back (S2)", async () => {
    await start();
    const save = vi.spyOn(Storage.prototype, "setItem");
    savedElsewhere({ compactPanelTabs: "on", interfaceSize: 175 });
    await vi.advanceTimersByTimeAsync(0);

    expect(zooms().at(-1)).toBe(1.75);
    expect(useAppearanceStore.getState().compactPanelTabs).toBe("on");
    expect(save).toHaveBeenCalledTimes(1);
  });

  it("keeps the last of several quick choices, one zoom at a time", async () => {
    await start();
    let finish: () => void = () => undefined;
    vi.mocked(zoom.setWebviewZoom).mockImplementationOnce(() => new Promise((resolve) => { finish = resolve; }));
    choose(110);
    await vi.advanceTimersByTimeAsync(0);
    choose(125);
    choose(150);
    await vi.advanceTimersByTimeAsync(0);
    expect(zooms()).toEqual([1, 1.1]);

    finish();
    await vi.advanceTimersByTimeAsync(0);
    expect(zooms()).toEqual([1, 1.1, 1.5]);
    expect(useInterfaceSizeStore.getState().shown).toBe(150);
  });

  it("keeps what is on screen when the webview refuses, and starts even so", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(zoom.setWebviewZoom).mockRejectedValue(new Error("not allowed"));
    choose(150);
    await start();
    expect(useInterfaceSizeStore.getState().shown).toBe(100);
  });
});

describe("Automatic (S16)", () => {
  it("is the default and follows the window to another monitor once it settles", async () => {
    await start();
    expect(useAppearanceStore.getState().interfaceSize).toBe("auto");
    expect(zooms()).toEqual([1]);

    vi.mocked(monitors.readWindowMonitor).mockResolvedValue(UHD);
    for (let i = 0; i < 5; i += 1) monitorMayHaveChanged();
    await vi.advanceTimersByTimeAsync(1_000);

    expect(monitors.readWindowMonitor).toHaveBeenCalledTimes(2);
    expect(zooms()).toEqual([1, 1.5]);
  });

  it("starts at the monitor's size", async () => {
    vi.mocked(monitors.readWindowMonitor).mockResolvedValue(QHD);
    await start();
    expect(zooms()).toEqual([1.25]);
  });

  it("does not touch a size the user chose", async () => {
    choose(90);
    await start();
    vi.mocked(monitors.readWindowMonitor).mockResolvedValue(UHD);
    monitorMayHaveChanged();
    await vi.advanceTimersByTimeAsync(1_000);
    expect(zooms()).toEqual([0.9]);

    choose("auto");
    await vi.advanceTimersByTimeAsync(0);
    expect(zooms()).toEqual([0.9, 1.5]);
  });

  it("is 100 % when the monitor cannot be read", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(monitors.readWindowMonitor).mockRejectedValue(new Error("no monitor"));
    await start();
    expect(zooms()).toEqual([1]);
  });
});

describe("Zoom in, Zoom out and Reset zoom (S5)", () => {
  const press = (key: string, init: KeyboardEventInit = {}) => {
    act(() => {
      dispatchShortcut(new KeyboardEvent("keydown", { key, metaKey: true, cancelable: true, ...init }));
    });
    return useAppearanceStore.getState().interfaceSize;
  };

  it("step from the size on screen, Automatic included, stop at both ends, and reset to 100 %", async () => {
    vi.mocked(monitors.readWindowMonitor).mockResolvedValue(QHD);
    await start();
    renderHook(() => {
      useInterfaceSizeShortcuts();
    });
    const run = (id: "view.zoomIn" | "view.zoomOut" | "view.zoomReset", times = 1) => {
      act(() => {
        for (let i = 0; i < times; i += 1) runShortcut(id);
      });
      return useAppearanceStore.getState().interfaceSize;
    };

    expect(run("view.zoomIn")).toBe(150);
    expect(run("view.zoomIn", 9)).toBe(200);
    expect(run("view.zoomReset")).toBe(100);
    expect(run("view.zoomOut")).toBe(90);
    expect(run("view.zoomOut", 9)).toBe(80);
  });

  it("answer to ⌘+ (with or without Shift), ⌘- and ⌘0 on macOS", () => {
    setKeyPlatform("mac");
    renderHook(() => {
      useInterfaceSizeShortcuts();
    });
    expect(formatShortcut("view.zoomIn")).toBe("⌘+");
    expect(formatShortcut("view.zoomOut")).toBe("⌘-");
    expect(formatShortcut("view.zoomReset")).toBe("⌘0");

    expect(press("=", { code: "Equal" })).toBe(110);
    expect(press("+", { code: "Equal", shiftKey: true })).toBe(125);
    // A layout with + on its own key (Spanish, German…), and the number pad.
    expect(press("+", { code: "BracketRight" })).toBe(150);
    expect(press("-", { code: "Minus" })).toBe(125);
    expect(press("0", { code: "Digit0" })).toBe(100);
  });

  it("have no keys on Linux and Windows: the terminal keeps them", () => {
    renderHook(() => {
      useInterfaceSizeShortcuts();
    });
    for (const id of ["view.zoomIn", "view.zoomOut", "view.zoomReset"] as const) expect(formatShortcut(id)).toBe("");
    expect(press("-", { metaKey: false, ctrlKey: true })).toBe("auto");
    expect(press("_", { metaKey: false, ctrlKey: true, shiftKey: true })).toBe("auto");
  });
});
