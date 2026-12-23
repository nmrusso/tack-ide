import { emitTo, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { PAGE_BACKGROUND, shownColorScheme } from "@/shared/lib/colorScheme";
import type { DiffWindowState } from "../domain/types";

/**
 * The diff popped out into its own OS window (TECHNICAL.md §5, Diff pane): a second webview window
 * of the app (`diff`, `capabilities/diff-window.json`) loading the UI at `#diff-window`, which shows
 * only the diff. The main window tells it what to show (`diff-window:state`) and it says when it is
 * ready for that (`diff-window:ready`); the backend's events (`changes-updated`,
 * `review-comments-changed`) reach both windows, so it reloads and its review comments stay in step
 * on their own. Each window learns that the other went from its `tauri://destroyed` event.
 */

const DIFF_WINDOW_LABEL = "diff";
const MAIN_WINDOW_LABEL = "main";
const DIFF_WINDOW_HASH = "#diff-window";
const STATE_EVENT = "diff-window:state";
const READY_EVENT = "diff-window:ready";
const DESTROYED_EVENT = "tauri://destroyed";

/** Whether this webview is the popped-out diff (it renders only the diff). */
export function isDiffWindow(): boolean {
  return typeof window !== "undefined" && window.location.hash === DIFF_WINDOW_HASH;
}

/**
 * Opens the diff's window, or brings it to the front when it is open. Resolves once it exists;
 * rejects when it cannot be made.
 */
export async function openDiffWindow(title: string): Promise<void> {
  const existing = await WebviewWindow.getByLabel(DIFF_WINDOW_LABEL);
  if (existing) {
    await existing.setFocus();
    return;
  }
  const created = new WebviewWindow(DIFF_WINDOW_LABEL, {
    url: `index.html${DIFF_WINDOW_HASH}`,
    title,
    width: 1100,
    height: 760,
    minWidth: 480,
    minHeight: 320,
    // Its page starts in the same theme: nothing else shows before it.
    backgroundColor: PAGE_BACKGROUND[shownColorScheme()],
  });
  await new Promise<void>((resolve, reject) => {
    void created.once("tauri://created", () => {
      resolve();
    });
    void created.once<unknown>("tauri://error", (event) => {
      reject(new Error(String(event.payload)));
    });
  });
}

/** Tells the diff's window what to show. */
export function sendDiffWindowState(state: DiffWindowState): Promise<void> {
  return emitTo(DIFF_WINDOW_LABEL, STATE_EVENT, state);
}

/** The diff's window asks for what to show (it just loaded). */
export function onDiffWindowReady(listener: () => void): Promise<UnlistenFn> {
  return listen(READY_EVENT, () => {
    listener();
  });
}

/** The diff's window closed. */
export function onDiffWindowClosed(listener: () => void): Promise<UnlistenFn> {
  return listen(DESTROYED_EVENT, () => {
    listener();
  }, { target: { kind: "WebviewWindow", label: DIFF_WINDOW_LABEL } });
}

// The diff's own window.

/** What the main window says to show. */
export function onDiffWindowState(listener: (state: DiffWindowState) => void): Promise<UnlistenFn> {
  return listen<DiffWindowState>(STATE_EVENT, (event) => {
    listener(event.payload);
  });
}

/** Asks the main window for what to show. */
export function announceDiffWindowReady(): Promise<void> {
  return emitTo(MAIN_WINDOW_LABEL, READY_EVENT);
}

/** The main window went (the app is closing): the diff goes with it. */
export function onMainWindowClosed(listener: () => void): Promise<UnlistenFn> {
  return listen(DESTROYED_EVENT, () => {
    listener();
  }, { target: { kind: "WebviewWindow", label: MAIN_WINDOW_LABEL } });
}

export function closeThisWindow(): Promise<void> {
  return getCurrentWindow().close();
}

export function setThisWindowTitle(title: string): Promise<void> {
  return getCurrentWindow().setTitle(title);
}
