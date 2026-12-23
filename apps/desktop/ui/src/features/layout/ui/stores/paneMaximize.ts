import { useEffect } from "react";
import { create } from "zustand";

/**
 * A center pane maximized (TECHNICAL.md §5, Layout): it takes the whole center (dockview hides the
 * other panes) and the side panels step aside (hidden, still mounted, no handle at the window's edge) until it is restored —
 * with the same button, its shortcut, or `Esc` when nothing else takes it. The pane grid owns the
 * maximizing (it registers how, `setPaneMaximizer`); this store says which pane is maximized so the
 * shell and the panes' headers follow.
 */
interface PaneMaximizeState {
  /** The maximized pane of the shown project, or `null`. */
  paneId: string | null;
  /** How the pane grid maximizes, once it registered (`setPaneMaximizer`). */
  maximizer: PaneMaximizer | null;
}

/** What the pane grid does when asked to maximize or restore. */
export interface PaneMaximizer {
  /** Maximizes `paneId` (the focused pane by default), or restores it when it is the maximized one. */
  toggle: (paneId?: string) => void;
  /** Restores the maximized pane; whether there was one. */
  restore: () => boolean;
}

export const usePaneMaximizeStore = create<PaneMaximizeState>()(() => ({ paneId: null, maximizer: null }));

/** The grid registers how it maximizes (`null` when it goes). */
export function setPaneMaximizer(next: PaneMaximizer | null): void {
  usePaneMaximizeStore.setState({ maximizer: next });
}

/** The grid says which pane is maximized now. */
export function setMaximizedPane(paneId: string | null): void {
  if (usePaneMaximizeStore.getState().paneId !== paneId) usePaneMaximizeStore.setState({ paneId });
}

export function togglePaneMaximized(paneId?: string): void {
  usePaneMaximizeStore.getState().maximizer?.toggle(paneId);
}

/** Restores the maximized pane, if any: what `Esc` does first while one is. Whether one was. */
export function restoreMaximizedPane(): boolean {
  const { paneId, maximizer } = usePaneMaximizeStore.getState();
  if (paneId === null) return false;
  return maximizer?.restore() ?? false;
}

/** Where `Esc` belongs to something else: a terminal, a text field, an open dialog or menu. */
const KEEPS_ESCAPE = ".xterm, input, textarea, select, [contenteditable=true], [role=dialog], [role=menu], [role=listbox]";

/**
 * `Esc` that nothing else took (not prevented, not typed in a terminal, a field, a dialog or a menu)
 * restores the maximized pane. A terminal's `Esc` always stays the terminal's.
 */
export function useEscapeRestoresMaximizedPane(): void {
  const maximized = usePaneMaximizeStore((s) => s.paneId !== null);
  useEffect(() => {
    if (!maximized) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented || event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) return;
      if (event.target instanceof Element && event.target.closest(KEEPS_ESCAPE)) return;
      if (restoreMaximizedPane()) event.preventDefault();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [maximized]);
}
