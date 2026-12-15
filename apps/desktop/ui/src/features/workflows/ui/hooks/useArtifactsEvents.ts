import { useSubscription } from "@/shared/hooks/useSubscription";
import { onArtifactsChanged } from "@/features/workflows/adapters/workflowsApi";
import { useArtifactsStore } from "@/features/workflows/ui/stores/artifactsStore";

/** Routes `artifacts-changed` to the artifacts store while mounted (it refetches what it shows). */
export function useArtifactsEvents(): void {
  useSubscription(() =>
    onArtifactsChanged((event) => {
      useArtifactsStore.getState().handleChanged(event);
    }),
  );
}
