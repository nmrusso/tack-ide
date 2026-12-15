import * as api from "@/features/workflows/adapters/workflowsApi";
import { useSessionProgressStore } from "@/features/workflows/ui/stores/sessionProgressStore";
import { useSubscription } from "@/shared/hooks/useSubscription";

/**
 * App-level wiring of the sessions list's plan badges: when a watched working tree's artifacts
 * change, the badges of every session working there are read again. Mount once, at the app's root.
 */
export function useWorkflowProgress(): void {
  useSubscription(() =>
    api.onArtifactsChanged((event) => {
      useSessionProgressStore.getState().refreshRoot(event.root);
    }),
  );
}
