/**
 * The right panel as a small dock (TECHNICAL.md §5, Right panel): its tabs sit in groups stacked top
 * to bottom, each group showing one of its tabs. Which tabs there are is the composition root's
 * (it registers them, `RightPanel`'s `tabs`); the dock only knows their ids. Every tab is in exactly
 * one group, so each tab's content is mounted at most once (no double watching or fetching); a group
 * never ends up empty. Pure functions over a plain value: the store keeps one per project and saves it.
 */

/** A tab's id, as the composition root registers it. */
export type PanelTab = string;

interface DockGroup {
  /** Stable id (React key, drop targets); not meaningful across projects. */
  id: string;
  tabs: PanelTab[];
  /** The tab the group shows (one of `tabs`). */
  active: PanelTab;
  /** Share of the panel's height, relative to the other groups' (flex grow). */
  size: number;
}

export interface DockLayout {
  groups: DockGroup[];
}

/** Where a dragged (or menu-moved) tab goes. */
export type DockTarget =
  /** Into a group's tab strip, before the tab at `index` (`tabs.length`: at the end). */
  | { kind: "tabs"; groupId: string; index: number }
  /** A new group above or below an existing one. */
  | { kind: "split"; groupId: string; where: "above" | "below" };

/** Smallest share a group can be resized to, relative to the others' total. */
export const MIN_GROUP_SHARE = 0.12;

let nextGroup = 0;
function newGroupId(): string {
  nextGroup += 1;
  return `group-${nextGroup}`;
}

/** One group with every registered tab, on the first; no group while none is registered. */
export function defaultDock(registered: readonly PanelTab[]): DockLayout {
  const [first] = registered;
  return first === undefined ? { groups: [] } : { groups: [{ id: "group-0", tabs: [...registered], active: first, size: 1 }] };
}

/**
 * Drops repeated tabs (and those `keep` refuses) and the groups left empty; each group's active tab
 * is one of its tabs and its size a positive number.
 */
function tidyDock(layout: DockLayout, keep: (tab: PanelTab) => boolean = () => true): DockGroup[] {
  const seen = new Set<PanelTab>();
  const groups: DockGroup[] = [];
  for (const group of layout.groups) {
    const tabs = group.tabs.filter((tab) => {
      if (seen.has(tab) || !keep(tab)) return false;
      seen.add(tab);
      return true;
    });
    const [first] = tabs;
    if (first === undefined) continue;
    const size = Number.isFinite(group.size) && group.size > 0 ? group.size : 1;
    groups.push({ id: group.id, tabs, active: tabs.includes(group.active) ? group.active : first, size });
  }
  return groups;
}

/**
 * Makes `layout` valid for the `registered` tabs: each in exactly one group (repeats and unknown tabs
 * dropped, missing ones added to the last group), no empty group, an active tab that is in its
 * group, sizes that are positive numbers.
 */
export function normalizeDock(layout: DockLayout, registered: readonly PanelTab[]): DockLayout {
  const groups = tidyDock(layout, (tab) => registered.includes(tab));
  if (groups.length === 0) return defaultDock(registered);
  const placed = new Set(groups.flatMap((group) => group.tabs));
  const missing = registered.filter((tab) => !placed.has(tab));
  const last = groups[groups.length - 1];
  if (last && missing.length > 0) groups[groups.length - 1] = { ...last, tabs: [...last.tabs, ...missing] };
  return { groups };
}

/** A stored layout read back (unchecked shape), or the default one when it is not a layout. */
export function parseDock(value: unknown, registered: readonly PanelTab[]): DockLayout {
  if (typeof value !== "object" || value === null || !("groups" in value) || !Array.isArray(value.groups)) {
    return defaultDock(registered);
  }
  const isTab = (tab: unknown): tab is PanelTab => typeof tab === "string";
  const groups: DockGroup[] = [];
  for (const raw of value.groups as unknown[]) {
    if (typeof raw !== "object" || raw === null) continue;
    const entry = raw as Partial<Record<keyof DockGroup, unknown>>;
    const tabs = Array.isArray(entry.tabs) ? entry.tabs.filter(isTab) : [];
    groups.push({
      id: newGroupId(),
      tabs,
      active: isTab(entry.active) ? entry.active : (tabs[0] ?? ""),
      size: typeof entry.size === "number" ? entry.size : 1,
    });
  }
  return normalizeDock({ groups }, registered);
}

/** What is stored: the groups without their ids. */
export function serializeDock(layout: DockLayout): unknown {
  return { groups: layout.groups.map(({ tabs, active, size }) => ({ tabs, active, size })) };
}

/** The group a tab is in. */
function groupOfTab(layout: DockLayout, tab: PanelTab): DockGroup | undefined {
  return layout.groups.find((group) => group.tabs.includes(tab));
}

/** Brings `tab` to the front of its group. */
export function selectTab(layout: DockLayout, tab: PanelTab): DockLayout {
  const group = groupOfTab(layout, tab);
  if (!group || group.active === tab) return layout;
  return { groups: layout.groups.map((g) => (g === group ? { ...g, active: tab } : g)) };
}

/**
 * Moves `tab` to `target` and shows it there. Its old group shows its neighbour when it was showing
 * it, and goes when it is left empty (its height goes to the others). A split takes half of the
 * group it splits.
 */
export function moveTab(layout: DockLayout, tab: PanelTab, target: DockTarget): DockLayout {
  const from = groupOfTab(layout, tab);
  const to = layout.groups.find((group) => group.id === target.groupId);
  if (!from || !to) return layout;
  // Splitting a group off itself when the tab is all it has changes nothing.
  if (target.kind === "split" && from === to && from.tabs.length === 1) return layout;

  const without = (group: DockGroup): DockGroup => {
    if (group !== from) return group;
    const index = group.tabs.indexOf(tab);
    const tabs = group.tabs.filter((t) => t !== tab);
    const active = group.active === tab ? (tabs[Math.max(0, index - 1)] ?? tabs[0] ?? tab) : group.active;
    return { ...group, tabs, active };
  };

  let groups: DockGroup[];
  if (target.kind === "tabs") {
    groups = layout.groups.map((group) => {
      const left = without(group);
      if (group !== to) return left;
      // The index counts the tab itself when it moves inside its own group.
      const own = from === to ? group.tabs.indexOf(tab) : -1;
      const index = own >= 0 && own < target.index ? target.index - 1 : target.index;
      const tabs = [...left.tabs];
      tabs.splice(Math.max(0, Math.min(index, tabs.length)), 0, tab);
      return { ...left, tabs, active: tab };
    });
  } else {
    groups = [];
    for (const group of layout.groups) {
      const left = without(group);
      if (group !== to) {
        groups.push(left);
        continue;
      }
      const half = left.size / 2;
      const added: DockGroup = { id: newGroupId(), tabs: [tab], active: tab, size: half };
      const kept = { ...left, size: half };
      if (target.where === "above") groups.push(added, kept);
      else groups.push(kept, added);
    }
  }
  return { groups: tidyDock({ groups }) };
}

/** Where the menu's "Move left / right" puts a tab: one step along its group. */
export function stepTab(layout: DockLayout, tab: PanelTab, step: -1 | 1): DockLayout {
  const group = groupOfTab(layout, tab);
  if (!group) return layout;
  const index = group.tabs.indexOf(tab);
  const next = index + step;
  if (next < 0 || next >= group.tabs.length) return layout;
  return moveTab(layout, tab, { kind: "tabs", groupId: group.id, index: step > 0 ? next + 1 : next });
}

/** The group next to the tab's own (`-1` above, `1` below), if any. */
function neighbourGroup(layout: DockLayout, tab: PanelTab, step: -1 | 1): DockGroup | undefined {
  const group = groupOfTab(layout, tab);
  if (!group) return undefined;
  return layout.groups[layout.groups.indexOf(group) + step];
}

/** Moves a tab to the end of the group above or below its own. */
export function moveTabToNeighbour(layout: DockLayout, tab: PanelTab, step: -1 | 1): DockLayout {
  const target = neighbourGroup(layout, tab, step);
  return target ? moveTab(layout, tab, { kind: "tabs", groupId: target.id, index: target.tabs.length }) : layout;
}

/**
 * Resizes the border under group `index`: `delta` (a share of the panel's height, positive moves it
 * down) goes from one side to the other, each keeping at least `MIN_GROUP_SHARE` of the total.
 */
export function resizeGroups(layout: DockLayout, index: number, delta: number): DockLayout {
  const above = layout.groups[index];
  const below = layout.groups[index + 1];
  if (!above || !below) return layout;
  const total = layout.groups.reduce((sum, group) => sum + group.size, 0);
  const pair = above.size + below.size;
  const min = MIN_GROUP_SHARE * total;
  const nextAbove = Math.min(Math.max(above.size + delta * total, min), pair - min);
  if (pair - min < min) return layout;
  const round = (value: number) => Math.round(value * 1000) / 1000;
  return {
    groups: layout.groups.map((group, i) => {
      if (i === index) return { ...group, size: round(nextAbove) };
      if (i === index + 1) return { ...group, size: round(pair - nextAbove) };
      return group;
    }),
  };
}

/** Every group the same height (a double-click on a border). */
export function equalizeGroups(layout: DockLayout): DockLayout {
  return { groups: layout.groups.map((group) => ({ ...group, size: 1 })) };
}
