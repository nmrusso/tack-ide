import { describe, expect, it, vi } from "vitest";
import { onWindowMonitorChange, readWindowMonitor } from "./windowMonitor";

const tauri = vi.hoisted(() => {
  const listeners = new Map<string, () => void>();
  const on = (name: string) => (listener: () => void) => {
    listeners.set(name, listener);
    return Promise.resolve(() => listeners.delete(name));
  };
  return {
    listeners,
    currentMonitor: vi.fn(),
    window: { onMoved: on("moved"), onResized: on("resized"), onScaleChanged: on("scale"), onFocusChanged: on("focus") },
  };
});
vi.mock("@tauri-apps/api/window", () => ({ currentMonitor: tauri.currentMonitor, getCurrentWindow: () => tauri.window }));

describe("the window's monitor (S16)", () => {
  it("is its height in its own pixels and the system's scaling, or null when unknown", async () => {
    tauri.currentMonitor.mockResolvedValueOnce({ name: "DP-1", size: { width: 3840, height: 2160 }, scaleFactor: 1.5 });
    expect(await readWindowMonitor()).toEqual({ height: 2160, scaleFactor: 1.5 });
    tauri.currentMonitor.mockResolvedValueOnce(null);
    expect(await readWindowMonitor()).toBeNull();
  });

  it("may have changed when the window moves, is resized, rescaled or focused, until told to stop", async () => {
    const changed = vi.fn();
    const stop = await onWindowMonitorChange(changed);
    for (const fire of [...tauri.listeners.values()]) fire();
    expect(changed).toHaveBeenCalledTimes(4);
    stop();
    expect(tauri.listeners.size).toBe(0);
  });
});
