/**
 * Handles between the center pane grid and what its panes show (TECHNICAL.md §5, Layout), so neither
 * reaches into the other's DOM:
 *
 * - Focus: a pane's content says how it takes the keyboard (`setPaneFocus`, named by the panel `api`
 *   it was given: the same panel id can show in two projects' grids); the grid calls it when the
 *   pane is focused (`focusPaneContent`).
 * - The grid's box: the workbench measures each project's grid (`setPaneGridMeasure`) and says when
 *   it changed size (`paneGridResized`); a pane that sizes itself to the grid (the preview) reads it
 *   (`paneGridBounds`) and follows it (`onPaneGridResize`).
 */

/** A box on screen (`DOMRect`'s part a pane needs). */
export interface PaneGridBounds {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

const focusHandles = new WeakMap<object, () => void>();

/** How the pane given `pane` (its panel `api`) takes the keyboard. Returns the function that forgets it. */
export function setPaneFocus(pane: object, focus: () => void): () => void {
  focusHandles.set(pane, focus);
  return () => {
    if (focusHandles.get(pane) === focus) focusHandles.delete(pane);
  };
}

/** Gives the keyboard to the pane's content; whether it said how. */
export function focusPaneContent(pane: object): boolean {
  const focus = focusHandles.get(pane);
  focus?.();
  return focus !== undefined;
}

const measures = new Map<string, () => PaneGridBounds>();
const listeners = new Map<string, Set<() => void>>();

/** Tells the panes following a project's grid that its box changed. */
export function paneGridResized(projectId: string): void {
  for (const listener of [...(listeners.get(projectId) ?? [])]) listener();
}

/** The workbench measures a project's grid with `measure`. Returns the function that stops it. */
export function setPaneGridMeasure(projectId: string, measure: () => PaneGridBounds): () => void {
  measures.set(projectId, measure);
  paneGridResized(projectId);
  return () => {
    if (measures.get(projectId) === measure) measures.delete(projectId);
  };
}

/** A project's grid's box on screen now, or `null` while it is not up. */
export function paneGridBounds(projectId: string): PaneGridBounds | null {
  return measures.get(projectId)?.() ?? null;
}

/** Calls `listener` whenever a project's grid changes size (or comes up). Returns the function that stops it. */
export function onPaneGridResize(projectId: string, listener: () => void): () => void {
  const set = listeners.get(projectId) ?? new Set();
  listeners.set(projectId, set);
  set.add(listener);
  return () => {
    set.delete(listener);
    if (set.size === 0 && listeners.get(projectId) === set) listeners.delete(projectId);
  };
}
