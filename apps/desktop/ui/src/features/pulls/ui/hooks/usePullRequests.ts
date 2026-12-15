import { onPullRequestChanged } from "@/features/pulls/adapters/pullsApi";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import { useSubscription } from "@/shared/hooks/useSubscription";

/** Routes `pull-request-changed` to the pulls store while mounted (the composition root mounts it once). */
export function usePullRequests(): void {
  useSubscription(() =>
    onPullRequestChanged((change) => {
      usePullsStore.getState().apply(change);
    }),
  );
}
