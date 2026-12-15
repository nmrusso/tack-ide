import { useEffect } from "react";
import { onProjectWorktreesChanged } from "@/features/projects/adapters/worktreesApi";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { useWorktreesStore } from "@/features/projects/ui/stores/worktreesStore";
import { useSubscription } from "@/shared/hooks/useSubscription";
import { useProjectTrustEvents } from "./useProjectsFeed";

/** Lists each project's worktrees as it opens and forgets closed projects; returns the function that stops it. */
function followOpenProjects(): () => void {
  const load = (projectId: string) => void useWorktreesStore.getState().load(projectId);
  for (const project of useProjectsStore.getState().projects) load(project.id);
  return useProjectsStore.subscribe((state, previous) => {
    if (state.projects === previous.projects) return;
    const before = new Set(previous.projects.map((p) => p.id));
    const now = new Set(state.projects.map((p) => p.id));
    for (const project of state.projects) if (!before.has(project.id)) load(project.id);
    for (const id of before) if (!now.has(id)) useWorktreesStore.getState().forget(id);
  });
}

/**
 * Keeps the open projects' worktrees and trust current while mounted: lists each project's worktrees as
 * it opens, follows `project-worktrees-changed` and `project-trust-changed`, and forgets closed projects.
 */
export function useProjectsEvents(): void {
  useSubscription(() =>
    onProjectWorktreesChanged(({ projectId, worktrees }) => {
      useWorktreesStore.getState().apply(projectId, worktrees);
    }),
  );
  useProjectTrustEvents();
  useEffect(() => followOpenProjects(), []);
}
