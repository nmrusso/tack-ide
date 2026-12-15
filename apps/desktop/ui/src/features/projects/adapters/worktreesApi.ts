import { commands, events } from "@/bindings";
import type { ProjectWorktree, ProjectWorktreesChange } from "@/features/projects/domain/types";

/** The worktrees of a project's repository, the main one first; none outside git. */
export async function listProjectWorktrees(projectId: string): Promise<ProjectWorktree[]> {
  return commands.listProjectWorktrees({ projectId });
}

/**
 * Calls `listener` whenever a project's worktrees change, inside or outside the app. Resolves to the
 * unsubscribe function.
 */
export async function onProjectWorktreesChanged(
  listener: (change: ProjectWorktreesChange) => void,
): Promise<() => void> {
  return events.projectWorktreesChanged.listen((event) => {
    listener(event.payload);
  });
}
