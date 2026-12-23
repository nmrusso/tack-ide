import { create } from "zustand";
import { loadPanelLayout, savePanelLayout } from "@/shared/adapters/panelLayoutStorage";
import {
  DEFAULT_PANEL_WIDTH,
  DEFAULT_SIDEBAR_SPLIT,
  clampSidebarSplit,
  parsePanelLayout,
  type PanelLayout,
  type PanelSide,
  type SidePanelLayout,
} from "../../domain/panelLayout";

export { PANEL_LAYOUT_STORAGE_KEY } from "@/shared/adapters/panelLayoutStorage";

interface PanelLayoutState extends PanelLayout {
  /** The width the user chose for `side` (the shell clamps it to the window when it shows it). */
  setWidth: (side: PanelSide, width: number) => void;
  resetWidth: (side: PanelSide) => void;
  /** What a drag of its border makes of `side`: its width, or hidden. */
  setSide: (side: PanelSide, layout: SidePanelLayout) => void;
  setCollapsed: (side: PanelSide, collapsed: boolean) => void;
  toggle: (side: PanelSide) => void;
  setSidebarSplit: (ratio: number) => void;
  resetSidebarSplit: () => void;
  /** Reads the saved layout again (startup does it on its own). */
  restore: () => void;
}

/** The state change that gives `side` the fields of `change`. */
const patchSide = (
  state: PanelLayout,
  side: PanelSide,
  change: Partial<SidePanelLayout>,
): Pick<PanelLayout, "left"> | Pick<PanelLayout, "right"> =>
  side === "left" ? { left: { ...state.left, ...change } } : { right: { ...state.right, ...change } };

const layoutOf = ({ left, right, sidebarSplit }: PanelLayout): PanelLayout => ({ left, right, sidebarSplit });

/**
 * The side panels' sizes and collapsed state (TECHNICAL.md §5, Layout), restored on startup and saved
 * on every change.
 */
export const usePanelLayoutStore = create<PanelLayoutState>()((set) => ({
  ...parsePanelLayout(loadPanelLayout()),
  setWidth: (side, width) => {
    set((state) => patchSide(state, side, { width: Math.round(width) }));
  },
  resetWidth: (side) => {
    set((state) => patchSide(state, side, { width: DEFAULT_PANEL_WIDTH[side] }));
  },
  setSide: (side, layout) => {
    set((state) => patchSide(state, side, layout));
  },
  setCollapsed: (side, collapsed) => {
    set((state) => patchSide(state, side, { collapsed }));
  },
  toggle: (side) => {
    set((state) => patchSide(state, side, { collapsed: !state[side].collapsed }));
  },
  setSidebarSplit: (ratio) => {
    set({ sidebarSplit: clampSidebarSplit(ratio) });
  },
  resetSidebarSplit: () => {
    set({ sidebarSplit: DEFAULT_SIDEBAR_SPLIT });
  },
  restore: () => {
    set(parsePanelLayout(loadPanelLayout()));
  },
}));

usePanelLayoutStore.subscribe((state, previous) => {
  if (state.left === previous.left && state.right === previous.right && state.sidebarSplit === previous.sidebarSplit) {
    return;
  }
  savePanelLayout(layoutOf(state));
});
