import { create } from "zustand";
import type { WorkContext } from "@/features/projects";

/**
 * Whether the PRs tab shows its list though the context has a pull request. By default it shows that
 * pull request; "All pull requests" goes to the list for this context only, so selecting another session
 * or subagent shows its own.
 */
interface PullsViewState {
  /** The context (`contextId`) the user went back to the list in. */
  listedFor: string | null;
  showList: (context: WorkContext) => void;
  /** The context's pull request again. */
  showDetail: () => void;
}

/** What the tab follows of a context: who is selected, and where the panels look. */
export function contextId({ projectId, sessionId, agentId, cwd }: WorkContext): string {
  return [projectId, sessionId, agentId, cwd].join("\n");
}

export const usePullsViewStore = create<PullsViewState>()((set) => ({
  listedFor: null,
  showList: (context) => {
    set({ listedFor: contextId(context) });
  },
  showDetail: () => {
    set({ listedFor: null });
  },
}));
