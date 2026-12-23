import { currentMonitor, getCurrentWindow } from "@tauri-apps/api/window";

/** The monitor this window is on: its height in its own pixels and the system's scaling; `null` when unknown. */
export async function readWindowMonitor(): Promise<{ height: number; scaleFactor: number } | null> {
  const monitor = await currentMonitor();
  return monitor && { height: monitor.size.height, scaleFactor: monitor.scaleFactor };
}

/**
 * Calls `listener` whenever this window may be on another monitor, or its monitor may have changed:
 * it moved, was resized, its scaling changed, or it got the keyboard back (Wayland tells no window
 * where it is). Often, while it is dragged. Resolves to the function that stops.
 */
export async function onWindowMonitorChange(listener: () => void): Promise<() => void> {
  const window = getCurrentWindow();
  const changed = () => {
    listener();
  };
  const unlisten = await Promise.all([
    window.onMoved(changed),
    window.onResized(changed),
    window.onScaleChanged(changed),
    window.onFocusChanged(changed),
  ]);
  return () => {
    for (const stop of unlisten) stop();
  };
}
