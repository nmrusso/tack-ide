import type { DropZone } from "@/features/layout";

/**
 * The center pane grid's rules as a pure model (TECHNICAL.md §5, Layout): given what a project's grid
 * shows — its panes in the grid's order, the panel each shows, the focused one — each operation says
 * what to do, and the dockview adapter (`ui/actions/paneGrid.ts`) does it. No React, no dockview.
 *
 * - A pane holds exactly one panel: a session (panel id = session id), an empty pane's placeholder,
 *   or a document (a kind another feature registered: a file, the diff, a run, the preview). A
 *   session or a document never shows in two panes; asking to show it again focuses its pane.
 * - A session shows in the focused pane, or in the terminal pane focused last while a document is
 *   focused. Documents open beside the focused pane, in a reusable document's place if there is one;
 *   tools (run, preview) split the focused terminal pane their way, or take the place of their kind.
 * - Closing a pane never closes its session; the pane before it takes the focus it had.
 * - A restored arrangement drops its documents and empties the panes of sessions not open here.
 */

/** What a panel is: a session's, an empty pane's, or a registered kind's (a document). */
type PanelRole = "session" | "empty" | "document";

/** What the model is told about panels (the pane-kind registry answers). */
export interface PanelRules {
  readonly roleOf: (panelId: string) => PanelRole;
  /** A document another document may take the place of (the diff; a file without unsaved changes). */
  readonly isReusable: (panelId: string) => boolean;
}

/** A pane and the panel it shows (`null`: none yet). */
export interface PaneView {
  readonly id: string;
  readonly panel: string | null;
}

/** A project's grid as the model sees it. */
export interface GridView {
  /** In the grid's order. */
  readonly panes: readonly PaneView[];
  readonly focused: string | null;
  /** The terminal (or empty) pane focused last: a session shows there while a document is focused. */
  readonly lastTerminalPane: string | null;
}

type SplitDirection = "left" | "right" | "above" | "below";

/** Where a new pane goes: beside `pane` (`null`: the grid has none) towards `direction`. */
export interface Beside {
  readonly pane: string | null;
  readonly direction: SplitDirection;
}

const SPLIT: Record<Exclude<DropZone, "center">, SplitDirection> = {
  left: "left",
  right: "right",
  top: "above",
  bottom: "below",
};

/** Share of a pane's width/height, from each edge, that drops as a split instead of a replace. */
const EDGE_BAND = 0.25;

function paneById(grid: GridView, paneId: string | null): PaneView | undefined {
  return paneId === null ? undefined : grid.panes.find((pane) => pane.id === paneId);
}

function paneShowing(grid: GridView, panelId: string): PaneView | undefined {
  return grid.panes.find((pane) => pane.panel === panelId);
}

function shows(grid: GridView, panelId: string): boolean {
  return paneShowing(grid, panelId) !== undefined;
}

/** The session a pane shows, or `null` (an empty pane, a document). */
export function sessionIn(rules: PanelRules, pane: PaneView | undefined): string | null {
  const panel = pane?.panel ?? null;
  return panel !== null && rules.roleOf(panel) === "session" ? panel : null;
}

function documentIn(rules: PanelRules, pane: PaneView | undefined): string | null {
  const panel = pane?.panel ?? null;
  return panel !== null && rules.roleOf(panel) === "document" ? panel : null;
}

/** A pane that shows a session or nothing (a terminal's place), not a document. */
function hostsTerminals(rules: PanelRules, pane: PaneView | undefined): pane is PaneView {
  return pane !== undefined && documentIn(rules, pane) === null;
}

function isReusableDocument(rules: PanelRules, pane: PaneView | undefined): boolean {
  const panel = documentIn(rules, pane);
  return panel !== null && rules.isReusable(panel);
}

/** The pane at `index` once `removed` is gone, or the one before it (the first). */
function paneBefore(grid: GridView, removed: PaneView): PaneView | undefined {
  const index = grid.panes.indexOf(removed);
  const remaining = grid.panes.filter((pane) => pane !== removed);
  return remaining[Math.max(0, index - 1)];
}

/** Where a session goes when it is not shown: the focused pane, unless that shows a document. */
function terminalTarget(grid: GridView, rules: PanelRules): PaneView | undefined {
  const candidates = [paneById(grid, grid.focused), paneById(grid, grid.lastTerminalPane), ...grid.panes];
  return candidates.find((pane) => hostsTerminals(rules, pane));
}

export type ShowSession =
  | { readonly do: "focus"; readonly pane: string }
  | { readonly do: "replace"; readonly pane: string }
  | { readonly do: "add"; readonly beside: Beside };

/** Shows a session: focuses its pane, else puts it in the focused terminal pane, else opens one on the left. */
export function showSession(grid: GridView, rules: PanelRules, sessionId: string): ShowSession {
  const shown = paneShowing(grid, sessionId);
  if (shown) return { do: "focus", pane: shown.id };
  const target = terminalTarget(grid, rules);
  if (target) return { do: "replace", pane: target.id };
  return { do: "add", beside: { pane: grid.panes[0]?.id ?? null, direction: "left" } };
}

export type ShowPanel =
  | { readonly do: "focus"; readonly pane: string }
  | { readonly do: "none" }
  /** The pane shows the panel instead; `refocus`: the pane that keeps the focus afterwards. */
  | { readonly do: "replace"; readonly pane: string; readonly refocus: string | null }
  /** A new pane; `inactive`: the focused pane keeps the focus. */
  | { readonly do: "add"; readonly beside: Beside; readonly inactive: boolean };

function shownAlready(grid: GridView, panelId: string, focus: boolean): ShowPanel | null {
  const shown = paneShowing(grid, panelId);
  if (!shown) return null;
  return focus ? { do: "focus", pane: shown.id } : { do: "none" };
}

function replacing(grid: GridView, pane: PaneView, focus: boolean): ShowPanel {
  const focused = grid.focused;
  return { do: "replace", pane: pane.id, refocus: !focus && focused !== null && focused !== pane.id ? focused : null };
}

/**
 * Shows a document: focuses its pane (when `focus`), else puts it in a reusable document's pane (the
 * focused one first), else in a new pane right of the focused one.
 */
export function showDocument(grid: GridView, rules: PanelRules, panelId: string, focus: boolean): ShowPanel {
  const already = shownAlready(grid, panelId, focus);
  if (already) return already;
  const focused = paneById(grid, grid.focused);
  const reusable = [focused, ...grid.panes].find((pane) => isReusableDocument(rules, pane));
  if (reusable) return replacing(grid, reusable, focus);
  const from = focused ?? grid.panes[0];
  return { do: "add", beside: { pane: from?.id ?? null, direction: "right" }, inactive: !focus };
}

export interface ToolPlacement {
  readonly focus: boolean;
  readonly direction: "right" | "below";
  /** A panel whose pane the tool takes (one of its kind), if the kind reuses. */
  readonly reuse?: (panelId: string) => boolean;
}

/**
 * Shows a tool (a run's terminal, the preview): focuses its pane (when `focus`), else takes the place
 * of a pane `reuse` names, else splits the focused terminal pane towards `direction`.
 */
export function showTool(grid: GridView, rules: PanelRules, panelId: string, placement: ToolPlacement): ShowPanel {
  const already = shownAlready(grid, panelId, placement.focus);
  if (already) return already;
  const { reuse } = placement;
  const reusable = reuse ? grid.panes.find((pane) => pane.panel !== null && reuse(pane.panel)) : undefined;
  if (reusable) return replacing(grid, reusable, placement.focus);
  const focused = paneById(grid, grid.focused);
  const from = [focused, ...grid.panes].find((pane) => hostsTerminals(rules, pane)) ?? focused ?? grid.panes[0];
  return { do: "add", beside: { pane: from?.id ?? null, direction: placement.direction }, inactive: !placement.focus };
}

/** A split of the focused pane: the new pane shows `session`, the project's first not shown, or is empty. */
export function splitPlan(
  grid: GridView,
  direction: "right" | "down",
  projectSessions: readonly string[],
): { readonly beside: Beside; readonly session: string | null } {
  const from = paneById(grid, grid.focused) ?? grid.panes[0];
  const session = projectSessions.find((id) => !shows(grid, id)) ?? null;
  return { beside: { pane: from?.id ?? null, direction: direction === "right" ? "right" : "below" }, session };
}

export type DropSession =
  | { readonly do: "focus" }
  | { readonly do: "replace"; readonly pane: string }
  | { readonly do: "add"; readonly beside: Beside };

/**
 * A session dropped on a pane: in its middle the pane shows it, on an edge a new pane does. One already
 * shown is only focused where it is. `null`: no such pane.
 */
export function dropSessionPlan(grid: GridView, sessionId: string, paneId: string, zone: DropZone): DropSession | null {
  const target = paneById(grid, paneId);
  if (!target) return null;
  if (shows(grid, sessionId)) return { do: "focus" };
  if (zone === "center") return { do: "replace", pane: target.id };
  return { do: "add", beside: { pane: target.id, direction: SPLIT[zone] } };
}

/** Which part of a pane a point is over: an edge band splits, the middle replaces. */
export function dropZoneAt(rect: { left: number; top: number; width: number; height: number }, x: number, y: number): DropZone {
  if (rect.width <= 0 || rect.height <= 0) return "center";
  const fx = (x - rect.left) / rect.width;
  const fy = (y - rect.top) / rect.height;
  const distances: [DropZone, number][] = [
    ["left", fx],
    ["right", 1 - fx],
    ["top", fy],
    ["bottom", 1 - fy],
  ];
  const [zone, distance] = distances.reduce((best, candidate) => (candidate[1] < best[1] ? candidate : best));
  return distance < EDGE_BAND ? zone : "center";
}

/**
 * A pane header dropped on another pane: on its middle, its header or a tab the two panes swap (a
 * pane never holds two panels as tabs); on an edge the pane moves there (dockview does it).
 */
export function headerDropSwaps(position: string, target: string): boolean {
  return position === "center" || target === "tab" || target === "header_space";
}

/** Exchanging what two panes show: both must exist, differ and show something. */
export function swapPlan(grid: GridView, fromPaneId: string, toPaneId: string): { readonly from: string; readonly to: string } | null {
  const from = paneById(grid, fromPaneId);
  const to = paneById(grid, toPaneId);
  if (!from || !to || from === to || from.panel === null || to.panel === null) return null;
  return { from: from.id, to: to.id };
}

export type ClosePane =
  | { readonly do: "closeDocument"; readonly panel: string }
  /** The pane goes; `next`: the pane focused afterwards (the focused one, or the one before it). */
  | { readonly do: "remove"; readonly pane: string; readonly next: string | null };

/** Closing a pane: a document's kind closes it (its pane follows); otherwise the pane goes, never its session. */
export function closePlan(grid: GridView, rules: PanelRules, paneId: string): ClosePane | null {
  const pane = paneById(grid, paneId);
  if (!pane) return null;
  const document = documentIn(rules, pane);
  if (document !== null) return { do: "closeDocument", panel: document };
  const kept = grid.focused !== null && grid.focused !== pane.id ? grid.focused : null;
  return { do: "remove", pane: pane.id, next: kept ?? paneBefore(grid, pane)?.id ?? null };
}

/**
 * A document's pane goes: the grid shrinks, or its last pane empties. `refocus`: when it was the
 * focused pane, the one that takes the focus (the pane before it); else `null`.
 */
export function removeDocumentPlan(
  grid: GridView,
  panelId: string,
): { readonly pane: string; readonly how: "remove" | "empty"; readonly refocus: string | null } | null {
  const pane = paneShowing(grid, panelId);
  if (!pane) return null;
  const how = grid.panes.length > 1 ? "remove" : "empty";
  const next = how === "remove" ? paneBefore(grid, pane) : pane;
  return { pane: pane.id, how, refocus: grid.focused === pane.id ? (next?.id ?? null) : null };
}

/** The sessions shown in the grid that are not open any more. */
export function staleSessionPanels(grid: GridView, rules: PanelRules, open: ReadonlySet<string>): string[] {
  return grid.panes.flatMap((pane) => {
    const session = sessionIn(rules, pane);
    return session !== null && !open.has(session) ? [session] : [];
  });
}

export type ClosedSessionPane =
  | { readonly do: "show"; readonly pane: string; readonly session: string }
  | { readonly do: "remove"; readonly pane: string }
  | { readonly do: "removePanel"; readonly panel: string };

/**
 * A closed session's pane: the focused one shows `takeOver` (the session now active in this project)
 * unless it shows already; otherwise the pane goes, the last one with its panel.
 */
export function closedSessionPane(grid: GridView, sessionId: string, takeOver: string | null): ClosedSessionPane | null {
  const pane = paneShowing(grid, sessionId);
  if (!pane) return null;
  if (pane.id === grid.focused && takeOver !== null && !shows(grid, takeOver)) {
    return { do: "show", pane: pane.id, session: takeOver };
  }
  return grid.panes.length > 1 ? { do: "remove", pane: pane.id } : { do: "removePanel", panel: sessionId };
}

export type Keyboard =
  | { readonly to: "session"; readonly session: string }
  | { readonly to: "document"; readonly panel: string }
  | { readonly to: "nothing" };

/** Where the keyboard goes for a pane: its session's terminal, its document, or nowhere (an empty pane). */
export function keyboardTarget(rules: PanelRules, pane: PaneView | undefined): Keyboard {
  const panel = pane?.panel ?? null;
  if (panel === null) return { to: "nothing" };
  switch (rules.roleOf(panel)) {
    case "session":
      return { to: "session", session: panel };
    case "document":
      return { to: "document", panel };
    case "empty":
      return { to: "nothing" };
  }
}

export type FocusFollow = { readonly do: "nothing" } | { readonly do: "clear" } | { readonly do: "activate"; readonly session: string };

/** The pane the user focused: its session becomes the active one; an empty pane clears it; a document leaves it. */
export function followFocusedPane(rules: PanelRules, pane: PaneView, activeId: string | null): FocusFollow {
  if (documentIn(rules, pane) !== null) return { do: "nothing" };
  const session = sessionIn(rules, pane);
  if (session === null) return { do: "clear" };
  return session === activeId ? { do: "nothing" } : { do: "activate", session };
}

/** The terminal pane focused last, once `pane` takes the focus. */
export function terminalPaneAfterFocus(rules: PanelRules, pane: PaneView | undefined, previous: string | null): string | null {
  return hostsTerminals(rules, pane) ? pane.id : previous;
}

/** Another project's grid shows: the session that takes the keyboard (its focused or first pane's, else `firstSession`). */
export function sessionToShowFor(grid: GridView | undefined, rules: PanelRules, firstSession: string | null): string | null {
  const pane = grid ? (paneById(grid, grid.focused) ?? grid.panes[0]) : undefined;
  return sessionIn(rules, pane) ?? firstSession;
}

/** A saved arrangement as stored (dockview's serialized layout; the model reads none of it). */
export interface SavedArrangement {
  readonly grid: unknown;
  readonly panels: unknown;
}

/** Whether a stored value looks like a saved arrangement. */
export function isSerializedLayout(value: unknown): value is SavedArrangement {
  return typeof value === "object" && value !== null && "grid" in value && "panels" in value;
}

export type CleanupStep = { readonly do: "remove"; readonly pane: string } | { readonly do: "empty"; readonly pane: string };

/**
 * What a restored arrangement needs, in order: its documents' panes go (the last pane empties), then
 * panes of sessions not open in this project (`ours`) come back empty.
 */
export function restoreCleanup(grid: GridView, rules: PanelRules, ours: (sessionId: string) => boolean): CleanupStep[] {
  const steps: CleanupStep[] = [];
  let count = grid.panes.length;
  const emptied = new Set<string>();
  for (const pane of grid.panes) {
    if (documentIn(rules, pane) === null) continue;
    if (count > 1) {
      steps.push({ do: "remove", pane: pane.id });
      count -= 1;
    } else {
      steps.push({ do: "empty", pane: pane.id });
      emptied.add(pane.id);
    }
  }
  const removed = new Set(steps.flatMap((step) => (step.do === "remove" ? [step.pane] : [])));
  for (const pane of grid.panes) {
    if (removed.has(pane.id) || emptied.has(pane.id) || pane.panel === null) continue;
    const owned = rules.roleOf(pane.panel) === "empty" || ours(pane.panel);
    if (!owned) steps.push({ do: "empty", pane: pane.id });
  }
  return steps;
}

export type AfterRestore = { readonly do: "activate"; readonly session: string } | { readonly do: "show"; readonly session: string } | { readonly do: "nothing" };

/**
 * Once restored: in the shown project the focused pane's session takes the keyboard; otherwise the
 * active session of this project (`activeHere`) shows.
 */
export function afterRestore(
  grid: GridView,
  rules: PanelRules,
  context: { readonly shown: boolean; readonly activeHere: string | null },
): AfterRestore {
  const focused = sessionIn(rules, paneById(grid, grid.focused));
  if (context.shown && focused !== null) return { do: "activate", session: focused };
  if (context.activeHere !== null) return { do: "show", session: context.activeHere };
  return { do: "nothing" };
}

/** An applied arrangement: its focused (or first) pane, remembered when it hosts terminals, and its session. */
export function afterLayoutApplied(
  grid: GridView,
  rules: PanelRules,
): { readonly terminalPane: string | null; readonly session: string | null } {
  const pane = paneById(grid, grid.focused) ?? grid.panes[0];
  return { terminalPane: hostsTerminals(rules, pane) ? pane.id : null, session: sessionIn(rules, pane) };
}
