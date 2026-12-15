import type { TFunction } from "i18next";
import { selectedRunOf, useAgentsStore } from "@/features/agents";
import * as api from "@/features/changes/adapters/diffWindowApi";
import type { DiffWindowFailure, DiffWindowState } from "@/features/changes/domain/types";
import { useSessionsStore } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import { useChangesStore } from "../stores/changesStore";
import { useDiffWindowStore } from "../stores/diffWindowStore";

/**
 * The diff in its own OS window (TECHNICAL.md §5, Diff pane). In the main window: moving the open
 * diff there and keeping that window in step (`popOutDiff`). In the diff's window: following what
 * the main window says (`followMainWindow`).
 */

/** Stops following the stores and the window's events, if they are followed. */
function stopFollowing(): void {
  useDiffWindowStore.getState().stopFollowing?.();
}

/** What the window should show now: the open diff, its layout, and whose review it takes. */
function currentState(): DiffWindowState {
  const { diff, diffMode } = useChangesStore.getState();
  const { sessions, activeId } = useSessionsStore.getState();
  const session = sessions.find((s) => s.id === activeId);
  const subagent = session ? (selectedRunOf(useAgentsStore.getState(), session.id) ?? null) : null;
  return {
    source: diff?.source ?? null,
    mode: diffMode,
    review: session ? { session, subagent } : null,
  };
}

/** Tells the window what to show (nothing once it is closed, even by a reset that left followers). */
function send(): void {
  if (!useDiffWindowStore.getState().open) return;
  api.sendDiffWindowState(currentState()).catch((error: unknown) => {
    console.warn("cannot update the diff's window", error);
  });
}

function follow(): void {
  stopFollowing();
  let disposed = false;
  const unlisteners: (() => void)[] = [];
  const keep = (pending: Promise<() => void>) => {
    pending.then(
      (stop) => {
        if (disposed) stop();
        else unlisteners.push(stop);
      },
      (error: unknown) => {
        console.warn("cannot follow the diff's window", error);
      },
    );
  };
  keep(api.onDiffWindowReady(send));
  keep(
    api.onDiffWindowClosed(() => {
      windowClosed();
    }),
  );
  const stores = [
    useChangesStore.subscribe((state, previous) => {
      if (state.diff?.source !== previous.diff?.source || state.diffMode !== previous.diffMode) send();
    }),
    useSessionsStore.subscribe((state, previous) => {
      if (state.activeId !== previous.activeId || state.sessions !== previous.sessions) send();
    }),
    useAgentsStore.subscribe((state, previous) => {
      if (state.selected !== previous.selected || state.runs !== previous.runs) send();
    }),
  ];
  const stop = () => {
    disposed = true;
    for (const unlisten of [...unlisteners, ...stores]) unlisten();
    if (useDiffWindowStore.getState().stopFollowing === stop) useDiffWindowStore.setState({ stopFollowing: null });
  };
  useDiffWindowStore.setState({ stopFollowing: stop });
}

/** The window went: the diff closes with it. */
function windowClosed(): void {
  if (!useDiffWindowStore.getState().open) return;
  stopFollowing();
  if (useChangesStore.getState().diff) useChangesStore.getState().closeDiff();
  useDiffWindowStore.setState({ open: false });
}

const FAILURE_TEXT = { cannotOpen: "changes.diff.popOutFailed" } as const satisfies Record<DiffWindowFailure, string>;

/** Why the diff could not move to its own window, in the user's language. */
function failureText(t: TFunction, failure: DiffWindowFailure): string {
  return t(FAILURE_TEXT[failure]);
}

/**
 * Moves the open diff to its own window (or brings that window to the front): its pane goes, the
 * window shows it and keeps following. A window that cannot open leaves the diff in its pane; the
 * store records why and a toast says it.
 */
export async function popOutDiff(): Promise<void> {
  const path = useChangesStore.getState().diff?.source.file.path;
  if (path === undefined) return;
  const wasOpen = useDiffWindowStore.getState().open;
  if (!wasOpen) {
    follow();
    useDiffWindowStore.setState({ open: true });
  }
  try {
    await api.openDiffWindow(i18n.t("changes.diff.window.title", { path }));
    useDiffWindowStore.setState({ failure: null });
    send();
  } catch (error) {
    console.warn("cannot open the diff's window", error);
    if (!wasOpen) {
      stopFollowing();
      useDiffWindowStore.setState({ open: false });
    }
    const failure: DiffWindowFailure = "cannotOpen";
    useDiffWindowStore.setState({ failure });
    showToast(failureText(i18n.t, failure), "warning");
  }
}

// The diff's own window.

/**
 * Follows what the main window says to show (`onState`; the first answer's layout becomes the diff's,
 * later the window's own choice stands), asks for it once listening, and closes this window when the
 * main one goes. Returns the stop.
 */
export function followMainWindow(onState: (state: DiffWindowState) => void): () => void {
  let disposed = false;
  const stops: (() => void)[] = [];
  const keep = (pending: Promise<() => void>) =>
    pending.then((stop) => {
      if (disposed) stop();
      else stops.push(stop);
    });
  let first = true;
  Promise.all([
    keep(
      api.onDiffWindowState((next) => {
        if (first) useChangesStore.getState().setDiffMode(next.mode);
        first = false;
        onState(next);
      }),
    ),
    keep(
      api.onMainWindowClosed(() => {
        void api.closeThisWindow();
      }),
    ),
  ])
    .then(() => (disposed ? undefined : api.announceDiffWindowReady()))
    .catch((error: unknown) => {
      console.warn("the diff's window cannot follow the main window", error);
    });
  return () => {
    disposed = true;
    for (const stop of stops) stop();
  };
}

/** Shows in this window the diff the main window said (none: the diff closes). */
export function showWindowState(state: DiffWindowState): void {
  const store = useChangesStore.getState();
  if (state.source === null) {
    if (store.diff) store.closeDiff();
  } else if (store.diff?.source.key !== state.source.key) {
    void store.openDiff(state.source);
  }
}

/** Titles this window (after the file it shows). */
export function titleThisWindow(title: string): void {
  api.setThisWindowTitle(title).catch((error: unknown) => {
    console.warn("cannot title the diff's window", error);
  });
}
