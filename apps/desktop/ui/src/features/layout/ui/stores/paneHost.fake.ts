import { SESSION_PANEL } from "../../domain/paneIds";
import { focusPaneContent } from "./paneHandles";
import { setPaneHost, type OpenPaneOptions, type PaneContent, type PaneHost, type PaneSize } from "./paneHost";
import { paneKindOf } from "./paneKinds";

/**
 * A fake of the center pane grid (the layout ports, TECHNICAL.md §5 Layout), for tests of a feature
 * that opens panes without the workbench (which only the composition root may render). It keeps, per
 * project, the registered kinds' panels opened through `openPane` after the sessions it is given, and
 * draws each with its kind's header and pane (no dockview: a pane is a `region` named by its title).
 * It answers what the real grid answers: what is shown, each pane's minimum size (the grid's own
 * 100×100 unless its content asked for more), and focus (the pane's handle, else its kind's).
 *
 * A project can also be given a saved arrangement (dockview's layout JSON, as a session set saves
 * it): `arrangeFakePanes`, or the layout port applying one. Its panes are then that layout's leaves,
 * in order, instead of the sessions it was given; the layout port answers it as the saved one.
 *
 * Usage: `installFakePaneGrid()` in `beforeEach`, then render `<FakePaneGrid projectId=… />`
 * (`../components/PaneGrid.fake.tsx`), which draws this state.
 */

/** The grid's own minimum size of a pane (the workbench's). */
const GRID_MINIMUM: PaneSize = { width: 100, height: 100 };

export interface FakePanel {
  readonly panelId: string;
  readonly projectId: string;
  readonly params: unknown;
  /** The panel `api` its pane is given: its id, and the title it sets. */
  readonly api: { readonly id: string; readonly setTitle: (title: string) => void };
}

let panels: readonly FakePanel[] = [];
/** The title each pane set (its panel id until it sets one). */
export const fakePaneTitles = new Map<string, string>();
const titles = fakePaneTitles;
const minimums = new Map<string, PaneSize>();
const sessionsShown = new Map<string, readonly string[]>();
const arrangements = new Map<string, Record<string, unknown>>();
const listeners = new Set<() => void>();
let version = 0;

function changed(): void {
  version += 1;
  for (const listener of [...listeners]) listener();
}

/** Calls `listener` whenever the fake grid changes. Returns the function that stops it. */
export function subscribeFakePaneGrid(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** The fake grid's version: it changes with every change (for `useSyncExternalStore`). */
export function fakePaneGridVersion(): number {
  return version;
}

/** The panes opened through the ports, in opening order. */
export function fakePanels(): readonly FakePanel[] {
  return panels;
}

/** Which sessions a project's fake grid shows first (its `FakePaneGrid` says so while mounted). */
export function showFakeSessions(projectId: string, sessionIds: readonly string[] | null): void {
  if (sessionIds === null) sessionsShown.delete(projectId);
  else sessionsShown.set(projectId, sessionIds);
}

/** The panel `api` a pane is given: its id, and the title it sets. */
export function panelApi(panelId: string): FakePanel["api"] {
  return {
    id: panelId,
    setTitle: (title) => {
      if (titles.get(panelId) === title) return;
      titles.set(panelId, title);
      changed();
    },
  };
}

interface ArrangedPane {
  readonly paneId: string;
  readonly views: readonly string[];
  readonly activeView: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The panes of a saved layout's grid, depth first (the order the grid shows them in). */
function panesOf(node: unknown): ArrangedPane[] {
  if (!isRecord(node)) return [];
  if (node.type === "branch" && Array.isArray(node.data)) return node.data.flatMap(panesOf);
  if (node.type !== "leaf" || !isRecord(node.data)) return [];
  const { id, views, activeView } = node.data;
  return [
    {
      paneId: typeof id === "string" ? id : "",
      views: Array.isArray(views) ? views.filter((view): view is string => typeof view === "string") : [],
      activeView: typeof activeView === "string" ? activeView : null,
    },
  ];
}

function arrangedPanes(projectId: string): ArrangedPane[] {
  const grid = arrangements.get(projectId)?.grid;
  return isRecord(grid) ? panesOf(grid.root) : [];
}

/** Whether a project's arrangement shows `panelId` as a session's pane. */
function isArrangedSession(projectId: string, panelId: string | null): boolean {
  const saved = arrangements.get(projectId)?.panels;
  const panel = isRecord(saved) && panelId !== null ? saved[panelId] : undefined;
  return isRecord(panel) && panel.contentComponent === SESSION_PANEL;
}

/** Gives a project's fake grid a saved arrangement (dockview's layout JSON, parsed). */
export function arrangeFakePanes(projectId: string, layout: unknown): void {
  if (!isRecord(layout)) return;
  arrangements.set(projectId, layout);
  changed();
}

/** What a project's grid shows before the panes opened through the ports. */
function shownFirst(projectId: string): PaneContent[] {
  if (!arrangements.has(projectId)) {
    return (sessionsShown.get(projectId) ?? []).map((sessionId): PaneContent => ({ paneId: sessionId, sessionId }));
  }
  return arrangedPanes(projectId).map((pane) => ({
    paneId: pane.paneId,
    sessionId: isArrangedSession(projectId, pane.activeView) ? pane.activeView : null,
  }));
}

function focusPanel(panel: FakePanel): void {
  if (!focusPaneContent(panel.api)) paneKindOf(panel.panelId)?.focus?.(panel.panelId);
}

function open(panelId: string, options: OpenPaneOptions): void {
  const shown = panels.find((panel) => panel.panelId === panelId);
  if (shown) {
    if (options.focus) focusPanel(shown);
    return;
  }
  const projectId = options.projectId ?? panels[0]?.projectId ?? [...sessionsShown.keys()][0] ?? "";
  const panel: FakePanel = { panelId, projectId, params: options.params ?? {}, api: panelApi(panelId) };
  panels = [...panels, panel];
  changed();
  // Its content registers its focus handle when it mounts: focus it after the render.
  if (options.focus) {
    queueMicrotask(() => {
      focusPanel(panel);
    });
  }
}

const HOST: PaneHost = {
  open,
  remove: (panelId) => {
    if (!panels.some((panel) => panel.panelId === panelId)) return;
    panels = panels.filter((panel) => panel.panelId !== panelId);
    minimums.delete(panelId);
    changed();
  },
  rename: (from, to, params) => {
    panels = panels.map((panel) =>
      panel.panelId === from ? { ...panel, panelId: to, params, api: panelApi(to) } : panel,
    );
    changed();
  },
  isShown: (panelId, projectId) =>
    panels.some((panel) => panel.panelId === panelId && (projectId === null || panel.projectId === projectId)),
  panelIds: () => panels.map((panel) => panel.panelId),
  layoutJson: (projectId) => JSON.stringify(arrangements.get(projectId) ?? null),
  applyLayout: (projectId, layout) => {
    arrangeFakePanes(projectId, layout);
    const focused = arrangedPanes(projectId).find((pane) => pane.paneId === arrangements.get(projectId)?.activeGroup);
    const view = focused?.activeView ?? null;
    return isArrangedSession(projectId, view) ? view : null;
  },
  paneAt: () => null,
  dropSession: () => false,
  contents: (projectId) => [
    ...shownFirst(projectId),
    ...panels.filter((panel) => panel.projectId === projectId).map((panel): PaneContent => ({ paneId: panel.panelId, sessionId: null })),
  ],
  minimumSize: (projectId, panelId) =>
    HOST.isShown(panelId, projectId) ? (minimums.get(panelId) ?? GRID_MINIMUM) : null,
  keepMinimumSize: (_projectId, panelId, size) => {
    if (size === null) minimums.delete(panelId);
    else minimums.set(panelId, size);
  },
};

let uninstall: (() => void) | null = null;

/** Empties the fake grid and answers the layout ports with it (call in `beforeEach`). */
export function installFakePaneGrid(): void {
  uninstall?.();
  panels = [];
  titles.clear();
  minimums.clear();
  sessionsShown.clear();
  arrangements.clear();
  changed();
  uninstall = setPaneHost(HOST);
}

