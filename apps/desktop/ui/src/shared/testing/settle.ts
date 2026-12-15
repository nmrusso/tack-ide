import { act } from "@testing-library/react";

/** Captured before any test installs fake timers, so a flush always reaches the real event loop. */
const realSetTimeout = globalThis.setTimeout;

/**
 * Waits one real macrotask: every promise chain already queued runs to the end first, however many
 * `await`s it has (fake timers are left alone; they move only when a test advances them).
 */
export function flushPromises(): Promise<void> {
  return new Promise((resolve) => {
    realSetTimeout(resolve, 0);
  });
}

/** Flushes pending promises inside `act`, so React renders what they changed. */
export async function settle(): Promise<void> {
  await act(flushPromises);
}

/** A `keydown` as a real keyboard dispatches it (bubbling, cancelable). */
export function keydown(key: string, mods: KeyboardEventInit = {}): KeyboardEvent {
  return new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...mods });
}

/** Presses `key` on the page (the global shortcut dispatcher listens there) and settles. */
export async function press(key: string, mods: KeyboardEventInit = {}): Promise<void> {
  act(() => {
    document.body.dispatchEvent(keydown(key, mods));
  });
  await settle();
}
