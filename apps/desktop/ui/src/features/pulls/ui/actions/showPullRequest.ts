import { useRightPanelStore } from "@/features/layout";
import { usePullsViewStore } from "@/features/pulls/ui/stores/pullsViewStore";

/** Brings the PRs tab to the front on the pull request of the work context. */
export function showPullRequest(): void {
  usePullsViewStore.getState().showDetail();
  useRightPanelStore.getState().show("pulls");
}
