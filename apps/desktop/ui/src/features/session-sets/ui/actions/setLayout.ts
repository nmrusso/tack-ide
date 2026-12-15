import { EMPTY_PANEL, isEmptyPanePanel, newEmptyPaneId, newPaneId, SESSION_PANEL } from "@/features/layout";

/**
 * A set's pane arrangement is the project grid's dockview layout as it was saved, naming each
 * session's pane by the id the session had then (an entry's `layoutSlot`). Restoring gives every
 * entry a new session, so the layout is renamed to them before the grid takes it. Panes of entries
 * that did not come back keep their old id: the grid shows them empty (no such session is open).
 */

interface LayoutLeaf {
  type: "leaf";
  data: { views?: unknown; activeView?: unknown };
}

interface LayoutBranch {
  type: "branch";
  data: unknown;
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isLeaf(node: unknown): node is LayoutLeaf {
  return isObject(node) && node.type === "leaf" && isObject(node.data);
}

function isBranch(node: unknown): node is LayoutBranch {
  return isObject(node) && node.type === "branch" && Array.isArray(node.data);
}

const rename = (id: unknown, ids: ReadonlyMap<string, string>) =>
  typeof id === "string" ? (ids.get(id) ?? id) : id;

function renameNode(node: unknown, ids: ReadonlyMap<string, string>): unknown {
  if (isBranch(node)) {
    return { ...node, data: (node.data as unknown[]).map((child) => renameNode(child, ids)) };
  }
  if (isLeaf(node)) {
    const { views, activeView } = node.data;
    return {
      ...node,
      data: {
        ...node.data,
        ...(Array.isArray(views) ? { views: views.map((view) => rename(view, ids)) } : {}),
        ...(activeView !== undefined ? { activeView: rename(activeView, ids) } : {}),
      },
    };
  }
  return node;
}

/** The text as a saved grid layout (an object with a grid and its panels), or `null`. */
export function parseSetLayout(layoutJson: string): Record<string, unknown> | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(layoutJson);
  } catch {
    return null;
  }
  if (!isObject(parsed) || !isObject(parsed.grid) || !isObject(parsed.panels)) return null;
  return parsed;
}

/**
 * The saved layout with its sessions' panes renamed: `ids` maps an entry's `layoutSlot` to the
 * session that holds it now. `null` when the text is not a saved grid layout (nothing to arrange).
 */
export function remapSetLayout(layoutJson: string, ids: ReadonlyMap<string, string>): Record<string, unknown> | null {
  const layout = parseSetLayout(layoutJson);
  if (!layout) return null;
  const grid = layout.grid as Record<string, unknown>;
  const panels = Object.fromEntries(
    Object.entries(layout.panels as Record<string, unknown>).map(([id, panel]) => {
      const renamed = ids.get(id) ?? id;
      return [renamed, isObject(panel) ? { ...panel, id: renamed } : panel];
    }),
  );
  return { ...layout, grid: { ...grid, root: renameNode(grid.root, ids) }, panels };
}

type Layout = Record<string, unknown>;
interface LayoutNode {
  type: "leaf" | "branch";
  data: unknown;
  size?: unknown;
}

const isNode = (node: unknown): node is LayoutNode => isLeaf(node) || isBranch(node);

function gridOf(layout: Layout): Record<string, unknown> {
  return isObject(layout.grid) ? layout.grid : {};
}

const numberOr = (value: unknown, fallback: number) => (typeof value === "number" && value > 0 ? value : fallback);

/**
 * The columns a layout gives a side-by-side (horizontal) root, `share` wide in all: the root's own
 * children when it is laid out side by side already, else the whole root as one column.
 */
function columnsOf(layout: Layout, share: number): LayoutNode[] {
  const grid = gridOf(layout);
  const root = grid.root;
  if (!isNode(root)) return [];
  if (!isBranch(root)) return [{ ...root, size: share }];
  if (grid.orientation !== "HORIZONTAL") return [{ type: "branch", data: root.data, size: share }];
  const children = (root.data as unknown[]).filter(isNode);
  const sizes = children.map((child) => numberOr(child.size, 1));
  const total = sizes.reduce((sum, size) => sum + size, 0);
  return children.map((child, index) => ({ ...child, size: ((sizes[index] ?? 1) / total) * share }));
}

/**
 * `layout`'s panes with new pane ids (`groups` maps old to new), and every panel `taken` already
 * holds — or an empty pane's — under a new empty-pane id (`panels` maps old to new).
 */
function freshIds(
  node: unknown,
  groups: Map<string, string>,
  panels: Map<string, string>,
  taken: ReadonlySet<string>,
  newPane: () => string,
  newEmpty: () => string,
): unknown {
  if (isBranch(node)) {
    return { ...node, data: (node.data as unknown[]).map((child) => freshIds(child, groups, panels, taken, newPane, newEmpty)) };
  }
  if (!isLeaf(node)) return node;
  const { views, activeView } = node.data;
  const id = (node.data as { id?: unknown }).id;
  const pane = newPane();
  if (typeof id === "string") groups.set(id, pane);
  const renamePanel = (panel: unknown) => {
    if (typeof panel !== "string") return panel;
    if (!taken.has(panel) && !isEmptyPanePanel(panel)) return panel;
    const known = panels.get(panel);
    if (known) return known;
    const fresh = newEmpty();
    panels.set(panel, fresh);
    return fresh;
  };
  return {
    ...node,
    data: {
      ...node.data,
      id: pane,
      ...(Array.isArray(views) ? { views: views.map(renamePanel) } : {}),
      ...(activeView !== undefined ? { activeView: renamePanel(activeView) } : {}),
    },
  };
}

function firstPaneId(node: unknown): string | undefined {
  if (isLeaf(node)) {
    const id = (node.data as { id?: unknown }).id;
    return typeof id === "string" ? id : undefined;
  }
  return isBranch(node) ? (node.data as unknown[]).map(firstPaneId).find((id) => id !== undefined) : undefined;
}

/**
 * `added` (a restored set's arrangement) to the right of `current` (the panes shown now), half the
 * width each: the current panes stay as they are. The added panes get new pane ids, and a panel the
 * current grid holds already (a session it shows) or an empty pane's comes in as a new empty pane:
 * dockview's ids are unique per grid. The added arrangement's focused pane is the focused one.
 */
export function placeBeside(
  current: Layout,
  added: Layout,
  newPane: () => string = newPaneId,
  newEmpty: () => string = newEmptyPaneId,
): Layout {
  const grid = gridOf(current);
  const width = numberOr(grid.width, numberOr(gridOf(added).width, 800));
  const height = numberOr(grid.height, numberOr(gridOf(added).height, 600));
  const currentPanels = isObject(current.panels) ? current.panels : {};
  const taken = new Set(Object.keys(currentPanels));

  const groups = new Map<string, string>();
  const panels = new Map<string, string>();
  const addedGrid = gridOf(added);
  const renamed: Layout = {
    ...added,
    grid: { ...addedGrid, root: freshIds(addedGrid.root, groups, panels, taken, newPane, newEmpty) },
  };
  const addedPanels = Object.fromEntries(
    Object.entries(isObject(added.panels) ? added.panels : {}).map(([id, panel]) => {
      const fresh = panels.get(id);
      if (fresh) return [fresh, { id: fresh, contentComponent: EMPTY_PANEL }];
      return [id, panel];
    }),
  );
  const focusedAdded = typeof added.activeGroup === "string" ? groups.get(added.activeGroup) : undefined;

  // A maximized pane's place means nothing in the new tree.
  const currentGrid = Object.fromEntries(Object.entries(grid).filter(([key]) => key !== "maximizedNode"));
  return {
    ...current,
    grid: {
      ...currentGrid,
      root: { type: "branch", data: [...columnsOf(current, width / 2), ...columnsOf(renamed, width / 2)], size: height },
      width,
      height,
      orientation: "HORIZONTAL",
    },
    panels: { ...currentPanels, ...addedPanels },
    activeGroup: focusedAdded ?? firstPaneId(gridOf(renamed).root) ?? current.activeGroup,
  };
}

/** One pane showing one session, focused: the arrangement of a set saved without one. */
export function singlePaneLayout(sessionId: string, newPane: () => string = newPaneId): Layout {
  const pane = newPane();
  return {
    grid: {
      root: { type: "branch", data: [{ type: "leaf", data: { views: [sessionId], activeView: sessionId, id: pane }, size: 800 }], size: 600 },
      width: 800,
      height: 600,
      orientation: "HORIZONTAL",
    },
    panels: { [sessionId]: { id: sessionId, contentComponent: SESSION_PANEL } },
    activeGroup: pane,
  };
}
