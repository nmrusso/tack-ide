import { create } from "zustand";
import { loadPreference, savePreference } from "@/shared/adapters/localPreferences";
import {
  defaultDock,
  equalizeGroups,
  moveTab,
  moveTabToNeighbour,
  normalizeDock,
  parseDock,
  resizeGroups,
  selectTab,
  serializeDock,
  stepTab,
  type DockLayout,
  type DockTarget,
  type PanelTab,
} from "../../domain/rightDock";

export type { PanelTab } from "../../domain/rightDock";

/** Bumped when the stored shape changes; older entries are ignored. */
const DOCK_VERSION = 1;
const dockPreference = (key: string) => `rightPanelDock.${key}`;

/**
 * The right panel's dock (`rightDock`) of the shown project: which groups, which tabs in each and
 * which one each shows. Saved per project (keyed by its root, like the pane layout) on every change,
 * restored when the project shows again (the tabs in front stay the ones in front before the
 * switch); `null` key (no project) keeps an unsaved default. The tabs are the ones the composition
 * root registers (`setTabs`, through `RightPanel`); none before that. A module brings a tab to the
 * front with `show` (selecting a subagent shows Subagents).
 */
interface RightPanelState {
  /** What the layout is saved under (the project's root), or `null`. */
  key: string | null;
  /** The registered tabs, in their default order. */
  tabs: readonly PanelTab[];
  layout: DockLayout;
  /**
   * Registers the dock's tabs: the layout keeps only those and gains the new ones (read again from
   * what the project saved, so registering after `switchTo` restores it all the same).
   */
  setTabs: (tabs: readonly PanelTab[]) => void;
  /** Shows the layout saved for `key` (the default when there is none). */
  switchTo: (key: string | null) => void;
  /** Brings `tab` to the front of its group. */
  show: (tab: PanelTab) => void;
  move: (tab: PanelTab, target: DockTarget) => void;
  /** One step left or right along its group. */
  step: (tab: PanelTab, step: -1 | 1) => void;
  /** To the end of the group above (`-1`) or below (`1`). */
  moveToNeighbour: (tab: PanelTab, step: -1 | 1) => void;
  resize: (index: number, delta: number) => void;
  equalize: () => void;
  /** Back to one group with every tab. */
  reset: () => void;
  /** `reset` for an app that could not show: also before the project is known, then for the next one shown. */
  startOver: () => void;
  /** The next project shown gets the default dock, not the one it saved (`startOver`). */
  ignoresSaved: boolean;
}

function loadDock(key: string | null, tabs: readonly PanelTab[]): DockLayout {
  return key === null ? defaultDock(tabs) : parseDock(loadPreference(dockPreference(key), DOCK_VERSION), tabs);
}

const sameTabs = (a: readonly PanelTab[], b: readonly PanelTab[]) =>
  a.length === b.length && a.every((tab, index) => tab === b[index]);

export const useRightPanelStore = create<RightPanelState>()((set) => ({
  key: null,
  tabs: [],
  layout: defaultDock([]),
  ignoresSaved: false,
  setTabs: (tabs) => {
    set((state) => {
      if (sameTabs(state.tabs, tabs)) return state;
      const registered = [...tabs];
      const layout = state.key === null ? normalizeDock(state.layout, registered) : loadDock(state.key, registered);
      return { tabs: registered, layout };
    });
  },
  switchTo: (key) => {
    set((state) => {
      if (state.key === key) return state;
      if (state.ignoresSaved) return { key, layout: defaultDock(state.tabs), ignoresSaved: false };
      // The arrangement is the project's; the tabs in front stay the ones the user was looking at
      // (the upper group wins when two land in one group; at startup, the project's own).
      const saved = loadDock(key, state.tabs);
      const layout = state.key === null ? saved : state.layout.groups.reduceRight((next, group) => selectTab(next, group.active), saved);
      return { key, layout };
    });
  },
  show: (tab) => {
    set((state) => ({ layout: selectTab(state.layout, tab) }));
  },
  move: (tab, target) => {
    set((state) => ({ layout: moveTab(state.layout, tab, target) }));
  },
  step: (tab, step) => {
    set((state) => ({ layout: stepTab(state.layout, tab, step) }));
  },
  moveToNeighbour: (tab, step) => {
    set((state) => ({ layout: moveTabToNeighbour(state.layout, tab, step) }));
  },
  resize: (index, delta) => {
    set((state) => ({ layout: resizeGroups(state.layout, index, delta) }));
  },
  equalize: () => {
    set((state) => ({ layout: equalizeGroups(state.layout) }));
  },
  reset: () => {
    set((state) => ({ layout: defaultDock(state.tabs) }));
  },
  startOver: () => {
    set((state) => ({ layout: defaultDock(state.tabs), ignoresSaved: state.key === null }));
  },
}));

useRightPanelStore.subscribe((state, previous) => {
  // Showing a project saves nothing, unless it starts over.
  const isLoading = state.key !== previous.key && !previous.ignoresSaved;
  if (state.layout === previous.layout || state.key === null || isLoading) return;
  savePreference(dockPreference(state.key), DOCK_VERSION, serializeDock(state.layout));
});
