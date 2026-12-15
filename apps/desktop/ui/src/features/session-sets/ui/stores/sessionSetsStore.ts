import { create } from "zustand";
import * as api from "@/features/session-sets/adapters/sessionSetsApi";
import { newestFirst } from "@/features/session-sets/domain/sessionSets";
import type { SessionSetView } from "@/features/session-sets/domain/types";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";

/**
 * What is saved of each open project (TECHNICAL.md §3.5 "Session sets"): its session sets and its
 * sessions saved for later, and which of their dialogs is up. Pure state plus loading: the flows live
 * in `ui/actions/sessionSetActions.ts` and `ui/actions/savedSessionActions.ts`.
 */

/**
 * What saving a session for later stops or loses: its agent or a subagent works, or waits for the
 * user; it has no conversation to resume yet; a review comment on its work is being written.
 */
export type SaveConcern = "working" | "waiting" | "noConversation" | "comment";

/** Which dialog of the sets is up, and for what. */
export type SessionSetDialog =
  /** Save the project's open sessions: as a new set, or (`update`) into its active set. */
  | { kind: "save"; projectId: string; mode: "new" | "update" }
  /** Restore a set whose project has open sessions: what to do with them first. */
  | { kind: "restore"; setId: string; forget: boolean }
  | { kind: "rename"; setId: string }
  | { kind: "delete"; setId: string }
  /** Save one session for later, when saving stops or loses something: what, first. */
  | { kind: "saveForLater"; sessionId: string; concerns: readonly SaveConcern[] };

interface SessionSetsState {
  /** Sets by project id, most recently saved first; absent until listed. */
  byProject: Readonly<Record<string, readonly SessionSetView[]>>;
  /** Where listing each project's sets stands; absent until asked. */
  loadStates: Readonly<Record<string, LoadState>>;
  dialog: SessionSetDialog | null;
  /** The sessions saved for later being opened now (set ids). */
  opening: readonly string[];
  /** Lists the project's sets again (an answer older than a later request is dropped). */
  load: (projectId: string) => Promise<void>;
  /** Takes a set the backend returned (saved, updated, renamed) without waiting for the event. */
  put: (set: SessionSetView) => void;
  /** Forgets a set (deleted, or restored and forgotten). */
  drop: (setId: string) => void;
  setOpening: (setId: string, opening: boolean) => void;
  openDialog: (dialog: SessionSetDialog) => void;
  closeDialog: () => void;
}

const NO_SETS: readonly SessionSetView[] = [];

export const useSessionSetsStore = create<SessionSetsState>()((set, get) => {
  const mark = (projectId: string, loadState: LoadState) => {
    set((state) => ({ loadStates: { ...state.loadStates, [projectId]: loadState } }));
  };
  const loader = createKeyedLoader<string, SessionSetView[]>({
    key: (projectId) => projectId,
    fetch: (projectId) => api.listSessionSets(projectId),
    stateOf: (projectId) => get().loadStates[projectId],
    onStart: (projectId) => {
      mark(projectId, "loading");
    },
    onLoad: (projectId, sets) => {
      set((state) => ({
        byProject: { ...state.byProject, [projectId]: sets },
        loadStates: { ...state.loadStates, [projectId]: "loaded" },
      }));
    },
    onFail: (projectId, error) => {
      console.warn("cannot list the session sets", error);
      mark(projectId, "failed");
    },
  });
  return {
    byProject: {},
    loadStates: {},
    dialog: null,
    opening: [],
    load: loader.load,
    put: (saved) => {
      set((state) => {
        const others = (state.byProject[saved.projectId] ?? NO_SETS).filter((s) => s.id !== saved.id);
        return { byProject: { ...state.byProject, [saved.projectId]: [saved, ...others].sort(newestFirst) } };
      });
    },
    drop: (setId) => {
      set((state) => ({
        byProject: Object.fromEntries(
          Object.entries(state.byProject).map(([projectId, sets]) => [projectId, sets.filter((s) => s.id !== setId)]),
        ),
      }));
    },
    setOpening: (setId, opening) => {
      set((state) => {
        const others = state.opening.filter((id) => id !== setId);
        return { opening: opening ? [...others, setId] : others };
      });
    },
    openDialog: (dialog) => {
      set({ dialog });
    },
    closeDialog: () => {
      set({ dialog: null });
    },
  };
});

/** A project's sets, most recently saved first (a stable empty list until listed). */
export function setsOf(state: Pick<SessionSetsState, "byProject">, projectId: string): readonly SessionSetView[] {
  return state.byProject[projectId] ?? NO_SETS;
}

/** A set by id, in whichever project it is. */
export function findSet(setId: string): SessionSetView | undefined {
  for (const sets of Object.values(useSessionSetsStore.getState().byProject)) {
    const found = sets.find((s) => s.id === setId);
    if (found) return found;
  }
  return undefined;
}
