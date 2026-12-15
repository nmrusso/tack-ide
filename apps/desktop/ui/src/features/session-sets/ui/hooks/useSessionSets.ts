import { onSessionSetsChanged } from "@/features/session-sets/adapters/sessionSetsApi";
import { useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { useSubscription } from "@/shared/hooks/useSubscription";

/**
 * App-level wiring of session sets: a project's sets are listed again whenever the backend says
 * they changed (`session-sets-changed`: saved, updated, renamed, deleted, restored). Each project's
 * "Saved sets" lists them first when it mounts. Mount once, at the app's root.
 */
export function useSessionSets(): void {
  useSubscription(() =>
    onSessionSetsChanged((projectId) => {
      void useSessionSetsStore.getState().load(projectId);
    }),
  );
}
