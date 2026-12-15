import { create } from "zustand";
import * as api from "@/features/runs/adapters/runsApi";
import { configurationsKey, NO_CONFIGURATIONS, type ConfigurationsState } from "../../domain/runs";
import type { RunView } from "../../domain/types";

/**
 * The runs of every project (TECHNICAL.md §3.5 Runs) as the backend reports them (`runs-changed`
 * replaces the list), each project's run configurations as a worktree has them, and what the UI
 * remembers around them: the configuration chosen per project, the run each worktree's preview
 * follows, the run pane asked to take the keyboard. Pure state: the rules over runs are in
 * `domain/runs.ts`; the actions that talk to the backend and the terminal pool live in
 * `ui/actions/runActions.ts`.
 */

interface RunsState {
  /** Every run, oldest first. */
  runs: readonly RunView[];
  loaded: boolean;
  /** By `configurationsKey(projectId, worktree)`. */
  configurations: Readonly<Record<string, ConfigurationsState>>;
  /** The configuration each project runs by default (the last one picked or started). */
  chosen: Readonly<Record<string, string>>;
  /** The run a worktree's preview shows (the last one opened there). */
  followed: Readonly<Record<string, string>>;
  /** The run pane whose terminal takes the keyboard on the next `focusRequest`. */
  focusedRunId: string | null;
  focusRequest: number;
  load: () => Promise<void>;
  /** The backend's list now (`runs-changed`). */
  setRuns: (runs: readonly RunView[]) => void;
  /** One run as a command answered it (before its `runs-changed` arrives). */
  upsert: (run: RunView) => void;
  loadConfigurations: (projectId: string, worktree: string | null) => Promise<void>;
  choose: (projectId: string, key: string) => void;
  follow: (worktree: string, runId: string) => void;
  requestFocus: (runId: string | null) => void;
}

const INITIAL = {
  runs: [],
  loaded: false,
  configurations: {},
  chosen: {},
  followed: {},
  focusedRunId: null,
  focusRequest: 0,
} satisfies Partial<RunsState>;

export const useRunsStore = create<RunsState>()((set, get) => ({
  ...INITIAL,
  load: async () => {
    try {
      const runs = await api.listRuns();
      // A `runs-changed` heard meanwhile is newer than the list.
      if (!get().loaded) set({ runs, loaded: true });
    } catch (error) {
      console.warn("cannot list the runs", error);
      set({ loaded: true });
    }
  },
  setRuns: (runs) => {
    set({ runs, loaded: true });
  },
  upsert: (run) => {
    set((state) => {
      const index = state.runs.findIndex((r) => r.id === run.id);
      return { runs: index < 0 ? [...state.runs, run] : state.runs.map((r, i) => (i === index ? run : r)) };
    });
  },
  loadConfigurations: async (projectId, worktree) => {
    const key = configurationsKey(projectId, worktree);
    const previous = get().configurations[key]?.items ?? NO_CONFIGURATIONS;
    set((state) => ({ configurations: { ...state.configurations, [key]: { state: "loading", items: previous } } }));
    try {
      const items = await api.listRunConfigurations(projectId, worktree);
      set((state) => ({ configurations: { ...state.configurations, [key]: { state: "loaded", items } } }));
    } catch (error) {
      console.warn("cannot list the run configurations", error);
      set((state) => ({ configurations: { ...state.configurations, [key]: { state: "failed", items: previous } } }));
    }
  },
  choose: (projectId, key) => {
    set((state) => ({ chosen: { ...state.chosen, [projectId]: key } }));
  },
  follow: (worktree, runId) => {
    set((state) => ({ followed: { ...state.followed, [worktree]: runId } }));
  },
  requestFocus: (runId) => {
    set((state) => ({ focusedRunId: runId, focusRequest: state.focusRequest + 1 }));
  },
}));
