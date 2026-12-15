import type {
  AddPanelPositionOptions,
  DockviewApi,
  DockviewGroupPanel,
  DockviewWillDropEvent,
  IDockviewPanel,
  SerializedDockview,
} from "dockview-react";
import {
  EMPTY_PANEL,
  focusPaneContent,
  isEmptyPanePanel,
  newEmptyPaneId,
  paneKindOf,
  paneKinds,
  SESSION_PANEL,
  setMaximizedPane,
  setPaneHost,
  setPaneMaximizer,
  setSavedPaneLayouts,
  type DropZone,
  type OpenPaneOptions,
  type PaneHost,
  type PaneKind,
  type PaneSize,
} from "@/features/layout";
import { useProjectsStore } from "@/features/projects";
import { activateSession, findSession, firstSessionOf, sessionsOfProject, useSessionsStore } from "@/features/sessions";
import { loadLayout, saveLayout } from "../../adapters/layoutStorage";
import {
  afterLayoutApplied,
  afterRestore,
  closedSessionPane,
  closePlan,
  dropSessionPlan,
  dropZoneAt,
  followFocusedPane,
  headerDropSwaps,
  isSerializedLayout,
  keyboardTarget,
  removeDocumentPlan,
  restoreCleanup,
  sessionIn,
  sessionToShowFor,
  showDocument,
  showSession,
  showTool,
  splitPlan,
  staleSessionPanels,
  swapPlan,
  terminalPaneAfterFocus,
  type Beside,
  type GridView,
  type PanelRules,
  type PaneView,
  type ShowPanel,
} from "../../domain/layoutModel";

/**
 * The center pane grid's dockview adapter, one dockview per project (TECHNICAL.md §5, Layout). The
 * rules — where a session, a document or a tool shows, what closing, dropping or restoring does — are
 * the layout model's (`domain/layoutModel.ts`); this module reads each grid as the model sees it,
 * applies its decisions to dockview, and keeps the grids in step with the stores:
 *
 * - The sessions store says what to show: `activateSession(id)` shows the session and focuses its
 *   terminal; focusing a pane (click, `Ctrl+Shift+Arrow`) activates its session in turn.
 * - Other features open and remove their panes through the layout ports (`openPane`, `removePane`,
 *   `renamePane`), answered here while the workspace is mounted (`followStores`); a pane's content
 *   takes the keyboard through its kind or its registered focus handle, never a DOM query.
 * - Each project's arrangement is saved (`layoutStorage`) and restored once the open sessions are
 *   known. A pane keeps the minimum size its content asks for (`setPaneMinimumSize`) wherever it moves.
 */

export type PaneDirection = "left" | "right" | "up" | "down";

/** dockview's own minimum size for a pane, which applies again once a pane asks for none. */
const PANE_MINIMUM = 100;

interface Grid {
  projectId: string;
  root: string;
  api: DockviewApi;
  /** The saved layout was applied (or there was none); until then the grid shows nothing. */
  restored: boolean;
  /** The terminal (or empty) pane focused last: a session shows there while a document is focused. */
  lastTerminalPane: string | null;
  /** The minimum sizes panes' contents asked for, by panel, with the pane that keeps it now. */
  minimums: Map<string, { size: PaneSize; group: DockviewGroupPanel | undefined }>;
}

const grids = new Map<string, Grid>();
/** Depth of the grid changes made here: the grid's own events are ignored meanwhile. */
let mutating = 0;

const sessions = () => useSessionsStore.getState();
/** A stored arrangement dockview can read back. */
const isDockviewLayout = (value: unknown): value is SerializedDockview => isSerializedLayout(value);
const isActiveProject = (projectId: string) => useProjectsStore.getState().activeProjectId === projectId;

/** The panels as the layout model needs to know them (the pane-kind registry answers). */
const RULES: PanelRules = {
  roleOf: (panelId) => (isEmptyPanePanel(panelId) ? "empty" : paneKindOf(panelId) ? "document" : "session"),
  isReusable: (panelId) => {
    const kind = paneKindOf(panelId);
    return kind?.placement.as === "document" && (kind.reusable?.(panelId) ?? false);
  },
};

function mutate<T>(change: () => T): T {
  mutating += 1;
  try {
    return change();
  } finally {
    mutating -= 1;
  }
}

function groupById(api: DockviewApi, paneId: string | null): DockviewGroupPanel | undefined {
  return paneId === null ? undefined : api.groups.find((group) => group.id === paneId);
}

function panelIn(group: DockviewGroupPanel | undefined): IDockviewPanel | undefined {
  return group?.activePanel ?? group?.panels[0];
}

function paneOf(group: DockviewGroupPanel): PaneView {
  return { id: group.id, panel: panelIn(group)?.id ?? null };
}

/** A grid as the layout model sees it. */
function viewOf(grid: Grid): GridView {
  const { api } = grid;
  return { panes: api.groups.map(paneOf), focused: api.activeGroup?.id ?? null, lastTerminalPane: grid.lastTerminalPane };
}

function positionOf(api: DockviewApi, beside: Beside): AddPanelPositionOptions | undefined {
  const group = groupById(api, beside.pane);
  return group ? { referenceGroup: group, direction: beside.direction } : undefined;
}

function addSessionPanel(api: DockviewApi, sessionId: string, position?: AddPanelPositionOptions) {
  return api.addPanel({ id: sessionId, component: SESSION_PANEL, ...(position ? { position } : {}) });
}

type PanelParams = Record<string, unknown>;

/** A registered kind's panel (`params`: what it is given; none when `undefined`). */
function addDocumentPanel(
  api: DockviewApi,
  kind: PaneKind,
  panelId: string,
  params: PanelParams | undefined,
  position?: AddPanelPositionOptions,
  inactive = false,
) {
  const title = params === undefined ? undefined : kind.title?.(panelId, params);
  return api.addPanel({
    id: panelId,
    component: kind.name,
    ...(params !== undefined ? { params } : {}),
    ...(title !== undefined ? { title } : {}),
    ...(position ? { position } : {}),
    ...(inactive ? { inactive } : {}),
  });
}

function addEmptyPanel(api: DockviewApi, position?: AddPanelPositionOptions) {
  return api.addPanel({ id: newEmptyPaneId(), component: EMPTY_PANEL, ...(position ? { position } : {}) });
}

/** A panel's params as its pane was given them (`undefined` when it has none). */
function paramsOf(panel: IDockviewPanel): PanelParams | undefined {
  const params = panel.api.getParameters<PanelParams>();
  return Object.keys(params).length > 0 ? params : undefined;
}

/** What `openPane` was given as a pane's params (an object, or none). */
function asParams(params: unknown): PanelParams | undefined {
  return typeof params === "object" && params !== null ? (params as PanelParams) : undefined;
}

/** The same panel again (another place, same content): what swapping panes needs. */
function recreatePanel(api: DockviewApi, panel: IDockviewPanel, position: AddPanelPositionOptions): IDockviewPanel {
  const kind = paneKindOf(panel.id);
  if (kind) return addDocumentPanel(api, kind, panel.id, paramsOf(panel), position);
  return isEmptyPanePanel(panel.id) ? addEmptyPanel(api, position) : addSessionPanel(api, panel.id, position);
}

/**
 * Makes `group` show only what `add` puts there (added first, so the pane never disappears). A
 * document that went lets its kind release what it showed (a file without unsaved changes closes).
 */
function replaceIn(
  api: DockviewApi,
  group: DockviewGroupPanel,
  add: (position: AddPanelPositionOptions) => IDockviewPanel,
): IDockviewPanel {
  const previous = [...group.panels];
  const panel = add({ referenceGroup: group });
  for (const old of previous) api.removePanel(old, { removeEmptyGroup: false });
  panel.api.setActive();
  for (const old of previous) if (old.id !== panel.id) paneKindOf(old.id)?.release?.(old.id);
  return panel;
}

function setActive(api: DockviewApi, paneId: string | null): void {
  const group = groupById(api, paneId);
  if (group && api.activeGroup !== group) mutate(() => { group.api.setActive(); });
}

function save(grid: Grid): void {
  if (grid.restored) saveLayout(grid.root, grid.api.toJSON());
}

function gridOfSession(sessionId: string): Grid | undefined {
  const projectId = findSession(sessionId)?.projectId;
  return projectId ? grids.get(projectId) : undefined;
}

function gridOfPane(paneId: string): Grid | undefined {
  return [...grids.values()].find((grid) => groupById(grid.api, paneId));
}

function activeGrid(): Grid | undefined {
  const projectId = useProjectsStore.getState().activeProjectId;
  return projectId ? grids.get(projectId) : undefined;
}

/** The session now active, when it is one of `projectId`'s. */
function activeSessionOf(projectId: string): string | null {
  const { activeId } = sessions();
  return activeId !== null && findSession(activeId)?.projectId === projectId ? activeId : null;
}

/**
 * The keyboard goes to what `group` shows: its session's terminal, or its document (the content's
 * focus handle, else its kind's); an empty pane (or none) leaves no session active.
 */
function focusPane(group: DockviewGroupPanel | undefined): void {
  const target = keyboardTarget(RULES, group ? paneOf(group) : undefined);
  switch (target.to) {
    case "session":
      activateSession(target.session);
      return;
    case "document": {
      const panel = panelIn(group);
      if (!panel || !focusPaneContent(panel.api)) paneKindOf(target.panel)?.focus?.(target.panel);
      return;
    }
    case "nothing":
      sessions().clearActive();
  }
}

/** Shows a session: focuses the pane it is in, or puts it in its grid's focused (terminal) pane. */
function ensureShown(sessionId: string): void {
  const grid = gridOfSession(sessionId);
  if (!grid?.restored) return;
  const { api } = grid;
  const plan = showSession(viewOf(grid), RULES, sessionId);
  if (plan.do === "focus") {
    setActive(api, plan.pane);
    grid.lastTerminalPane = plan.pane;
    return;
  }
  const panel = mutate(() => {
    if (plan.do === "replace") {
      const target = groupById(api, plan.pane);
      if (target) return replaceIn(api, target, (position) => addSessionPanel(api, sessionId, position));
    }
    const added = addSessionPanel(api, sessionId, plan.do === "add" ? positionOf(api, plan.beside) : undefined);
    added.api.setActive();
    return added;
  });
  grid.lastTerminalPane = panel.group.id;
  save(grid);
}

/** Does what the model said to show a document or a tool (`add`: the panel, placed as told). */
function applyShowPanel(
  grid: Grid,
  plan: ShowPanel,
  add: (position: AddPanelPositionOptions | undefined, inactive: boolean) => IDockviewPanel,
): void {
  const { api } = grid;
  switch (plan.do) {
    case "none":
      return;
    case "focus":
      setActive(api, plan.pane);
      return;
    case "replace": {
      const target = groupById(api, plan.pane);
      if (!target) return;
      mutate(() => {
        replaceIn(api, target, (position) => add(position, false));
        groupById(api, plan.refocus)?.api.setActive();
      });
      break;
    }
    case "add":
      mutate(() => add(positionOf(api, plan.beside), plan.inactive));
      break;
  }
  save(grid);
}

/**
 * A document's pane goes (its file closed, the diff closed, its run forgotten): the grid shrinks, or
 * keeps one empty pane. If it was the focused pane, the pane before it takes the focus.
 */
function removeDocumentPanel(grid: Grid, panelId: string): void {
  const { api } = grid;
  const plan = removeDocumentPlan(viewOf(grid), panelId);
  const group = plan ? groupById(api, plan.pane) : undefined;
  if (!plan || !group) return;
  mutate(() => {
    if (plan.how === "remove") api.removeGroup(group);
    else replaceIn(api, group, (position) => addEmptyPanel(api, position));
  });
  save(grid);
  if (plan.refocus === null) return;
  const next = groupById(api, plan.refocus);
  if (next) mutate(() => { next.api.setActive(); });
  if (isActiveProject(grid.projectId)) focusPane(next);
}

/** A document's pane shows `to` instead (a renamed or moved file keeps its place). */
function renameDocumentPanel(grid: Grid, from: string, to: string, params: PanelParams | undefined): void {
  const panel = grid.api.getPanel(from);
  const kind = paneKindOf(to);
  if (!panel || !kind) return;
  mutate(() => {
    replaceIn(grid.api, panel.group, (position) => addDocumentPanel(grid.api, kind, to, params, position));
  });
  save(grid);
}

/** Panes of sessions that closed: they show the session taking over (focused pane), else they go. */
function dropClosedSessions(grid: Grid): void {
  const { api } = grid;
  const stale = staleSessionPanels(viewOf(grid), RULES, new Set(sessions().sessions.map((s) => s.id)));
  if (stale.length === 0) return;
  mutate(() => {
    for (const sessionId of stale) {
      const plan = closedSessionPane(viewOf(grid), sessionId, activeSessionOf(grid.projectId));
      if (plan?.do === "show") {
        const group = groupById(api, plan.pane);
        if (group) replaceIn(api, group, (position) => addSessionPanel(api, plan.session, position));
      } else if (plan?.do === "remove") {
        const group = groupById(api, plan.pane);
        if (group) api.removeGroup(group);
      } else if (plan?.do === "removePanel") {
        const panel = api.getPanel(plan.panel);
        if (panel) api.removePanel(panel);
      }
    }
  });
  save(grid);
}

/**
 * Puts a saved arrangement in the grid (call inside `mutate`): documents are not restored (their
 * panes go) and panes of sessions that are not open in the project come back empty.
 */
function applyLayout(grid: Grid, saved: unknown): void {
  const { api } = grid;
  if (isDockviewLayout(saved)) {
    try {
      api.fromJSON(saved);
    } catch (error) {
      console.warn("cannot restore the pane layout", error);
      api.clear();
    }
  }
  const ours = (sessionId: string) => findSession(sessionId)?.projectId === grid.projectId;
  for (const step of restoreCleanup(viewOf(grid), RULES, ours)) {
    const group = groupById(api, step.pane);
    if (!group) continue;
    if (step.do === "remove") api.removeGroup(group);
    else replaceIn(api, group, (position) => addEmptyPanel(api, position));
  }
  // A layout saved while a pane was maximized comes back with every pane.
  if (api.hasMaximizedGroup()) api.exitMaximizedGroup();
}

/** Applies the saved arrangement once the open sessions are known; gone sessions leave empty panes. */
function restore(grid: Grid): void {
  if (grid.restored || !sessions().loaded) return;
  mutate(() => {
    applyLayout(grid, loadLayout(grid.root));
  });
  grid.restored = true;
  save(grid);

  const next = afterRestore(viewOf(grid), RULES, {
    shown: isActiveProject(grid.projectId),
    activeHere: activeSessionOf(grid.projectId),
  });
  if (next.do === "activate") activateSession(next.session);
  else if (next.do === "show") ensureShown(next.session);
}

/**
 * The pane the user focused (click on it, its header or its terminal) activates its session; a
 * document pane leaves the active session as it is.
 */
function onPaneFocused(grid: Grid, group: DockviewGroupPanel | undefined): void {
  const pane = group ? paneOf(group) : undefined;
  grid.lastTerminalPane = terminalPaneAfterFocus(RULES, pane, grid.lastTerminalPane);
  if (mutating > 0 || !grid.restored || !pane || !isActiveProject(grid.projectId)) return;
  const follow = followFocusedPane(RULES, pane, sessions().activeId);
  if (follow.do === "clear") sessions().clearActive();
  else if (follow.do === "activate") activateSession(follow.session);
}

/** Resets a pane to the grid's own minimum size. */
function releaseMinimum(group: DockviewGroupPanel | undefined, api: DockviewApi): void {
  if (group && api.groups.includes(group)) group.api.setConstraints({ minimumWidth: PANE_MINIMUM, minimumHeight: PANE_MINIMUM });
}

/** The pane showing `panelId` keeps the size its content asked for (`null`: the grid's own again). */
function keepMinimumSize(grid: Grid, panelId: string, size: PaneSize | null): void {
  const { api } = grid;
  const kept = grid.minimums.get(panelId);
  const group = api.getPanel(panelId)?.group;
  if (kept && kept.group !== group) releaseMinimum(kept.group, api);
  if (size === null) {
    if (kept?.group === group) releaseMinimum(group, api);
    grid.minimums.delete(panelId);
    return;
  }
  group?.api.setConstraints({ minimumWidth: size.width, minimumHeight: size.height });
  grid.minimums.set(panelId, { size, group });
}

/** A pane that moved (dropped on an edge, swapped) takes its minimum size along; the pane it left lets go. */
function followMinimums(grid: Grid): void {
  for (const [panelId, kept] of [...grid.minimums]) {
    const group = grid.api.getPanel(panelId)?.group;
    if (group !== kept.group) keepMinimumSize(grid, panelId, kept.size);
  }
}

/** Starts managing a project's grid (its dockview is ready). Returns the function that stops it. */
export function registerGrid(projectId: string, root: string, api: DockviewApi): () => void {
  const grid: Grid = { projectId, root, api, restored: false, lastTerminalPane: null, minimums: new Map() };
  grids.set(projectId, grid);
  setPaneMaximizer(MAXIMIZER);
  const subscriptions = [
    api.onDidActiveGroupChange((group) => {
      onPaneFocused(grid, group);
    }),
    // Dockview restores on its own too (a pane added or removed while one is maximized).
    api.onDidMaximizedGroupChange(() => {
      syncMaximized();
    }),
    api.onDidLayoutChange(() => {
      followMinimums(grid);
      if (mutating === 0) save(grid);
    }),
  ];
  restore(grid);
  return () => {
    // Stops saving first: the grid being torn down must not overwrite the saved arrangement.
    grid.restored = false;
    for (const subscription of subscriptions) subscription.dispose();
    if (grids.get(projectId) === grid) grids.delete(projectId);
    syncMaximized();
  };
}

/** The maximized pane of the shown project's grid, if any. */
function maximizedGroup(grid: Grid | undefined): DockviewGroupPanel | undefined {
  return grid?.api.hasMaximizedGroup() ? grid.api.groups.find((group) => group.api.isMaximized()) : undefined;
}

/** Tells the shell (and the panes' headers) which pane of the shown project is maximized. */
function syncMaximized(): void {
  setMaximizedPane(maximizedGroup(activeGrid())?.id ?? null);
}

/**
 * Maximizes a pane (the focused one by default) or restores it: the pane takes the whole center
 * and keeps the keyboard; restoring gives every pane back, the keyboard staying in it.
 */
function toggleMaximized(paneId?: string): void {
  const grid = paneId ? gridOfPane(paneId) : activeGrid();
  const group = paneId && grid ? groupById(grid.api, paneId) : grid?.api.activeGroup;
  if (!grid || !group) return;
  if (group.api.isMaximized()) {
    group.api.exitMaximized();
  } else {
    setActive(grid.api, group.id);
    group.api.maximize();
  }
  syncMaximized();
  if (isActiveProject(grid.projectId)) focusPane(group);
}

function restoreMaximized(): boolean {
  const grid = activeGrid();
  const group = maximizedGroup(grid);
  if (!grid || !group) return false;
  grid.api.exitMaximizedGroup();
  syncMaximized();
  focusPane(group);
  return true;
}

const MAXIMIZER = { toggle: toggleMaximized, restore: restoreMaximized };

/**
 * Keeps the grids in step with the sessions and projects stores while the workspace is mounted,
 * answers the layout ports (`openPane`…) and lets each registered pane kind follow its own state.
 * Returns the function that stops it.
 */
export function followStores(): () => void {
  const stopHost = setPaneHost(HOST);
  const stopSessions = useSessionsStore.subscribe((state, previous) => {
    if (state.loaded && !previous.loaded) for (const grid of grids.values()) restore(grid);
    if (state.sessions !== previous.sessions) for (const grid of grids.values()) dropClosedSessions(grid);
    const asked = state.focusRequest !== previous.focusRequest || state.activeId !== previous.activeId;
    if (asked && state.activeId) ensureShown(state.activeId);
  });
  const stopProjects = useProjectsStore.subscribe((state, previous) => {
    if (state.activeProjectId === previous.activeProjectId) return;
    // A maximized pane does not outlive its project being shown.
    const left = previous.activeProjectId ? grids.get(previous.activeProjectId) : undefined;
    if (left?.api.hasMaximizedGroup()) left.api.exitMaximizedGroup();
    syncMaximized();
    if (!state.activeProjectId) return;
    followShownProject(state.activeProjectId);
  });
  const stopKinds = paneKinds().flatMap((kind) => (kind.follow ? [kind.follow()] : []));
  return () => {
    stopSessions();
    stopProjects();
    for (const stop of stopKinds) stop();
    stopHost();
  };
}

/** Another project's grid shows: its focused pane's session (or its first session) takes the focus. */
function followShownProject(projectId: string): void {
  if (activeSessionOf(projectId) !== null) return;
  const grid = grids.get(projectId);
  const next = sessionToShowFor(grid ? viewOf(grid) : undefined, RULES, firstSessionOf(projectId)?.id ?? null);
  if (next) activateSession(next);
  else sessions().clearActive();
}

/**
 * A session dropped on a pane: in its middle the pane shows it; on an edge the pane splits and the
 * new pane shows it. A session already shown is focused where it is (never in two panes), and one of
 * another project does not drop here. Returns whether it was taken.
 */
export function dropSession(sessionId: string, paneId: string, zone: DropZone): boolean {
  const grid = gridOfPane(paneId);
  if (!grid || findSession(sessionId)?.projectId !== grid.projectId) return false;
  const { api } = grid;
  const plan = dropSessionPlan(viewOf(grid), sessionId, paneId, zone);
  if (!plan) return false;
  if (plan.do === "replace") {
    const target = groupById(api, plan.pane);
    if (target) mutate(() => replaceIn(api, target, (position) => addSessionPanel(api, sessionId, position)));
    save(grid);
  } else if (plan.do === "add") {
    mutate(() => {
      addSessionPanel(api, sessionId, positionOf(api, plan.beside)).api.setActive();
    });
    save(grid);
  }
  activateSession(sessionId);
  return true;
}

/**
 * Splits the focused pane to the right or down. The new pane shows the first session of the project
 * not shown yet, or else is empty; it takes the focus.
 */
export function splitFocusedPane(direction: "right" | "down"): void {
  const grid = activeGrid();
  if (!grid?.restored) return;
  const { api } = grid;
  const plan = splitPlan(viewOf(grid), direction, sessionsOfProject(grid.projectId).map((s) => s.id));
  const panel = mutate(() => {
    const position = positionOf(api, plan.beside);
    const added = plan.session !== null ? addSessionPanel(api, plan.session, position) : addEmptyPanel(api, position);
    added.api.setActive();
    return added;
  });
  save(grid);
  focusPane(panel.group);
}

/** Focuses the pane next to the focused one in `direction` (by their place on screen), if any. */
export function focusAdjacentPane(direction: PaneDirection): void {
  const grid = activeGrid();
  const from = grid?.api.activeGroup;
  if (!grid || !from) return;
  const to = grid.api.adjacentGroupInDirection(from, direction);
  if (!to) return;
  const group = groupById(grid.api, to.id);
  mutate(() => {
    group?.api.setActive();
  });
  focusPane(group);
}

/**
 * Closes a pane (the focused one by default); its session stays open, just not shown. A document's
 * pane closes its document: a file with unsaved changes asks first.
 */
export function closePane(paneId?: string): void {
  const grid = paneId ? gridOfPane(paneId) : activeGrid();
  const target = paneId ?? grid?.api.activeGroup?.id;
  const plan = grid && target ? closePlan(viewOf(grid), RULES, target) : null;
  if (!grid || !plan) return;
  if (plan.do === "closeDocument") {
    // Its kind closes what it shows (the diff, a file: asking first when unsaved) and the pane
    // follows; without that the pane just goes (a run keeps running, the preview hides).
    const close = paneKindOf(plan.panel)?.close;
    if (close) close(plan.panel);
    else removeDocumentPanel(grid, plan.panel);
    return;
  }
  const { api } = grid;
  const group = groupById(api, plan.pane);
  if (!group) return;
  mutate(() => {
    api.removeGroup(group);
  });
  save(grid);
  const next = groupById(api, plan.next);
  if (next) mutate(() => { next.api.setActive(); });
  if (isActiveProject(grid.projectId)) focusPane(next);
}

/** Exchanges what two panes show; `to` (where `from`'s content lands) gets the focus. */
function swapGroups(grid: Grid, fromPaneId: string, toPaneId: string): void {
  const { api } = grid;
  const plan = swapPlan(viewOf(grid), fromPaneId, toPaneId);
  const from = groupById(api, plan?.from ?? null);
  const to = groupById(api, plan?.to ?? null);
  const moving = from?.panels[0];
  const staying = to?.panels[0];
  if (!from || !to || !moving || !staying) return;
  mutate(() => {
    api.removePanel(moving, { removeEmptyGroup: false });
    api.removePanel(staying, { removeEmptyGroup: false });
    recreatePanel(api, staying, { referenceGroup: from });
    recreatePanel(api, moving, { referenceGroup: to }).api.setActive();
  });
  save(grid);
  focusPane(to);
}

/**
 * Dockview is about to drop a dragged pane header. On another pane's middle or header the two panes
 * swap (a pane never holds two sessions as tabs); on an edge dockview moves the pane there itself.
 */
export function handleWillDrop(projectId: string, event: DockviewWillDropEvent): void {
  const grid = grids.get(projectId);
  const data = event.getData();
  if (!grid || data?.viewId !== grid.api.id) return;
  if (!headerDropSwaps(event.position, event.kind)) return;
  event.preventDefault();
  if (data.groupId !== event.group?.id && event.group) swapGroups(grid, data.groupId, event.group.id);
}

/** Exchanges what two panes of the same grid show; `to` (where `from`'s content lands) gets the focus. */
export function swapPanes(fromPaneId: string, toPaneId: string): void {
  const grid = gridOfPane(fromPaneId);
  if (grid) swapGroups(grid, fromPaneId, toPaneId);
}

/** The pane (of the shown project) under a point of the screen, with its box and the drop zone the point is in. */
function paneAtPoint(x: number, y: number): { paneId: string; rect: DOMRect; zone: DropZone } | null {
  const grid = activeGrid();
  const element = document.elementFromPoint(x, y);
  if (!grid || !element) return null;
  const group = grid.api.groups.find((g) => g.element.contains(element));
  if (!group) return null;
  const rect = group.element.getBoundingClientRect();
  return { paneId: group.id, rect, zone: dropZoneAt(rect, x, y) };
}

/** What each pane of a project's grid shows, in dockview's order (`null` = empty pane). */
export function paneContents(projectId: string): { paneId: string; sessionId: string | null }[] {
  const grid = grids.get(projectId);
  return grid ? viewOf(grid).panes.map((pane) => ({ paneId: pane.id, sessionId: sessionIn(RULES, pane) })) : [];
}

/** The focused pane of the shown project, if any. */
export function focusedPaneId(): string | null {
  return activeGrid()?.api.activeGroup?.id ?? null;
}

/** A project's root folder (its saved arrangement's key), from its grid or the projects store. */
function rootOf(projectId: string): string | undefined {
  return grids.get(projectId)?.root ?? useProjectsStore.getState().projects.find((p) => p.id === projectId)?.root;
}

/**
 * A project's pane arrangement as text (dockview's layout, naming each session's pane by its id):
 * what a session set saves. The saved one when its grid is not up; `"null"` when there is none.
 */
function projectLayoutJson(projectId: string): string {
  const grid = grids.get(projectId);
  if (grid?.restored) return JSON.stringify(grid.api.toJSON());
  const root = rootOf(projectId);
  return JSON.stringify(root ? (loadLayout(root) ?? null) : null);
}

/**
 * Arranges a project's panes as `layout` says (a restored session set), as a saved arrangement is
 * restored at startup: documents go, panes of sessions not open in the project come back empty.
 * When its grid is not up yet the layout is saved for it. Returns the session of the pane the
 * layout focuses, if any.
 */
function applyProjectLayout(projectId: string, layout: unknown): string | null {
  const grid = grids.get(projectId);
  if (!grid?.restored) {
    const root = rootOf(projectId);
    if (root && isDockviewLayout(layout)) saveLayout(root, layout);
    return null;
  }
  if (!isDockviewLayout(layout)) return null;
  mutate(() => {
    applyLayout(grid, layout);
  });
  save(grid);
  const applied = afterLayoutApplied(viewOf(grid), RULES);
  if (applied.terminalPane !== null) grid.lastTerminalPane = applied.terminalPane;
  return applied.session;
}

/** Shows a registered kind's panel where its kind says (`openPane`). */
function openDocument(panelId: string, options: OpenPaneOptions): void {
  const kind = paneKindOf(panelId);
  if (!kind) return;
  const params = asParams(options.params);
  const focus = options.focus ?? false;
  const { placement } = kind;
  // Documents show in the shown project's grid; a tool in the given project's (default: the shown one).
  const shown = useProjectsStore.getState().activeProjectId;
  const projectId = placement.as === "document" ? shown : (options.projectId ?? shown);
  const grid = projectId ? grids.get(projectId) : undefined;
  if (!grid?.restored) return;
  const view = viewOf(grid);
  const plan =
    placement.as === "document"
      ? showDocument(view, RULES, panelId, focus)
      : showTool(view, RULES, panelId, {
          focus,
          direction: placement.direction,
          ...(placement.reuseSameKind ? { reuse: (shown: string) => kind.owns(shown) } : {}),
        });
  applyShowPanel(grid, plan, (position, inactive) => addDocumentPanel(grid.api, kind, panelId, params, position, inactive));
}

/** Whether a panel shows in a project's grid, or in any grid (`null`). */
function isShown(panelId: string, projectId: string | null): boolean {
  if (projectId !== null) return grids.get(projectId)?.api.getPanel(panelId) !== undefined;
  return [...grids.values()].some((grid) => grid.api.getPanel(panelId) !== undefined);
}

/** The minimum size the grid keeps for the pane that shows `panelId` (its group's), if shown. */
function paneMinimumSize(projectId: string, panelId: string): PaneSize | null {
  const group = grids.get(projectId)?.api.getPanel(panelId)?.group;
  return group ? { width: group.minimumWidth, height: group.minimumHeight } : null;
}

/** What the grid answers through the layout ports (`@/layout`) while the workspace is mounted. */
const HOST: PaneHost = {
  open: openDocument,
  remove: (panelId) => {
    for (const grid of grids.values()) removeDocumentPanel(grid, panelId);
  },
  rename: (from, to, params) => {
    for (const grid of grids.values()) renameDocumentPanel(grid, from, to, asParams(params));
  },
  isShown,
  panelIds: () => [...new Set([...grids.values()].flatMap((grid) => grid.api.panels.map((panel) => panel.id)))],
  layoutJson: projectLayoutJson,
  applyLayout: applyProjectLayout,
  paneAt: paneAtPoint,
  dropSession,
  contents: paneContents,
  minimumSize: paneMinimumSize,
  keepMinimumSize: (projectId, panelId, size) => {
    const grid = grids.get(projectId);
    if (grid) keepMinimumSize(grid, panelId, size);
  },
};

/**
 * Registers where the projects' arrangements are kept (`@/layout`'s `setSavedPaneLayouts`): with no
 * workspace mounted the layout ports read and save the arrangement saved for each project's root.
 * Returns the function that unregisters it.
 */
export function registerSavedPaneLayouts(): () => void {
  return setSavedPaneLayouts({ layoutJson: projectLayoutJson, applyLayout: applyProjectLayout });
}

/** Forgets every grid (tests). */
export function resetPaneGrids(): void {
  grids.clear();
  mutating = 0;
}
