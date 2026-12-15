import { create } from "zustand";
import * as api from "@/features/projects/adapters/worktreesApi";
import type { ProjectWorktree } from "@/features/projects/domain/types";
import { useProjectsStore } from "./projectsStore";
import { omitKey } from "@/shared/lib/records";

/**
 * The worktrees of every open project (TECHNICAL.md §3.5, worktree discovery), as git last listed
 * them: read when a project opens, then replaced whole by each `project-worktrees-changed`.
 */
interface WorktreesState {
  /** By project id, the main worktree first; absent until listed, empty outside git. */
  byProject: Readonly<Record<string, readonly ProjectWorktree[]>>;
  load: (projectId: string) => Promise<void>;
  /** The backend's latest list for a project (an event): it wins over a read in flight. */
  apply: (projectId: string, worktrees: readonly ProjectWorktree[]) => void;
  forget: (projectId: string) => void;
}

/** Never a fresh `[]` from a selector (zustand compares by reference). */
export const NO_WORKTREES: readonly ProjectWorktree[] = [];

const isOpen = (projectId: string) => useProjectsStore.getState().projects.some((p) => p.id === projectId);

export const useWorktreesStore = create<WorktreesState>()((set) => {
  /**
   * The latest read or event per project: only its answer is kept. Outlives a reset harmlessly: an
   * answer is kept only for a project still open.
   */
  const tickets = new Map<string, number>();
  const nextTicket = (projectId: string): number => {
    const ticket = (tickets.get(projectId) ?? 0) + 1;
    tickets.set(projectId, ticket);
    return ticket;
  };
  const remember = (projectId: string, worktrees: readonly ProjectWorktree[]) => {
    if (!isOpen(projectId)) return;
    set((state) => ({ byProject: { ...state.byProject, [projectId]: worktrees } }));
  };
  return {
    byProject: {},
    load: async (projectId) => {
      const ticket = nextTicket(projectId);
      try {
        const worktrees = await api.listProjectWorktrees(projectId);
        if (tickets.get(projectId) === ticket) remember(projectId, worktrees);
      } catch (error) {
        console.warn("cannot list the project's worktrees", error);
      }
    },
    apply: (projectId, worktrees) => {
      nextTicket(projectId);
      remember(projectId, worktrees);
    },
    forget: (projectId) => {
      tickets.delete(projectId);
      set((state) => ({ byProject: omitKey(state.byProject, projectId) }));
    },
  };
});

/** A project's worktrees, the main one first (live). */
export function useProjectWorktrees(projectId: string | null | undefined): readonly ProjectWorktree[] {
  return useWorktreesStore((s) => (projectId ? s.byProject[projectId] : undefined) ?? NO_WORKTREES);
}
