import { useEffect } from "react";
import { onProjectTrustChanged } from "@/features/projects/adapters/projectsApi";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { useSubscription } from "@/shared/hooks/useSubscription";

/** Keeps each project's trust as `project-trust-changed` says while mounted. */
export function useProjectTrustEvents(): void {
  useSubscription(() =>
    onProjectTrustChanged(({ projectId, trusted }) => {
      useProjectsStore.getState().applyTrust(projectId, trusted);
    }),
  );
}

/**
 * The open projects in a window of its own (the popped-out diff), which has its own stores: loaded
 * once, their trust kept current. The main window has `useProjects()`.
 */
export function useProjectsFeed(): void {
  useProjectTrustEvents();
  useEffect(() => {
    void useProjectsStore.getState().load();
  }, []);
}
