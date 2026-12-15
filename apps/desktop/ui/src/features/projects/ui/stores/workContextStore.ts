import { create } from "zustand";
import { omitKey } from "@/shared/lib/records";

/** A worktree the user picked to look at, and the selection it was picked under. */
export interface WorkPin {
  /** The worktree folder shown. */
  path: string;
  /** The session active when it was picked; `null` with none. */
  sessionId: string | null;
  /** The subagent selected when it was picked; `null` with none. */
  agentId: string | null;
}

/**
 * The work context of each project (TECHNICAL.md §3.5, Context): which worktree Files, Changes and
 * Artifacts show. A project with nothing pinned is on Auto (where the selection works: the selected
 * subagent's worktree, else the session's own folder). From the main checkout the user may pick
 * another worktree to look at: a pin, which belongs to the selection it was made under (selecting a
 * session or subagent drops it) and counts only while that selection works in the main checkout.
 */
interface WorkContextState {
  /** Pinned worktree by project id; absent: Auto. */
  pinned: Readonly<Record<string, WorkPin>>;
  pin: (projectId: string, pin: WorkPin) => void;
  /** Back to Auto. */
  follow: (projectId: string) => void;
  /** Every project back to Auto (another session was selected). */
  clear: () => void;
}

export const useWorkContextStore = create<WorkContextState>()((set) => ({
  pinned: {},
  pin: (projectId, pin) => {
    set((state) => ({ pinned: { ...state.pinned, [projectId]: pin } }));
  },
  follow: (projectId) => {
    set((state) =>
      projectId in state.pinned
        ? { pinned: omitKey(state.pinned, projectId) }
        : state,
    );
  },
  clear: () => {
    set((state) => (Object.keys(state.pinned).length === 0 ? state : { pinned: {} }));
  },
}));
