import { create } from "zustand";
import { nextHistory, type ResourceSort } from "@/features/resources/domain/resourceRows";
import type { ResourceRow, ResourceTotals, ResourceUsage } from "@/features/resources/domain/types";
import { omitKey } from "@/shared/lib/records";

interface ResourcesState {
  /** The latest totals, from any sample (the button's label). */
  totals: ResourceTotals | null;
  cpuCount: number;
  /** The latest full sample's rows while the popover is open; `null` until the first one. */
  rows: ResourceRow[] | null;
  /** Each row's CPU since the popover opened (oldest first), by `rowKey`. */
  history: Record<string, number[]>;
  isOpen: boolean;
  sort: ResourceSort;
  /** Rows whose top processes show, by `rowKey`. */
  expanded: Record<string, true>;
  open: () => void;
  close: () => void;
  toggle: () => void;
  apply: (usage: ResourceUsage) => void;
  setSort: (sort: ResourceSort) => void;
  toggleExpanded: (key: string) => void;
}

const INITIAL = {
  totals: null,
  cpuCount: 1,
  rows: null,
  history: {},
  isOpen: false,
  sort: "cpu" as ResourceSort,
  expanded: {},
} satisfies Partial<ResourcesState>;

/**
 * What the app's processes use (TECHNICAL.md §3.5 Resources): the button's total, and while the
 * popover is open its rows and their CPU history (sparklines cover only the time it is open).
 */
export const useResourcesStore = create<ResourcesState>()((set, get) => ({
  ...INITIAL,
  open: () => {
    set({ isOpen: true, rows: null, history: {}, expanded: {} });
  },
  close: () => {
    set({ isOpen: false, rows: null, history: {}, expanded: {} });
  },
  toggle: () => {
    if (get().isOpen) get().close();
    else get().open();
  },
  apply: (usage) => {
    set((state) => {
      const totals = { totals: usage.totals, cpuCount: usage.cpuCount };
      if (usage.detail !== "full" || !state.isOpen) return totals;
      return { ...totals, rows: usage.rows, history: nextHistory(state.history, usage.rows) };
    });
  },
  setSort: (sort) => {
    set({ sort });
  },
  toggleExpanded: (key) => {
    set((state) => {
      if (!state.expanded[key]) return { expanded: { ...state.expanded, [key]: true } };
      return { expanded: omitKey(state.expanded, key) };
    });
  },
}));
