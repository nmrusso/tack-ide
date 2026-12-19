import { isNamedWorktree } from "@/features/pulls/domain/pullLookups";
import { worktreeContaining, type ProjectWorktree } from "@/features/projects";
import { trimmedPath } from "@/shared/lib/paths";

type Lookups = Parameters<typeof isNamedWorktree>[0];

/**
 * The worktree to ask about for the folder `path`: the one it is in, when the project's worktrees are
 * known. One the backend already named stays itself: once removed, the project's list would put it in
 * the worktree around it (the main one).
 */
export function worktreeRoot(lookups: Lookups, worktrees: readonly ProjectWorktree[], path: string): string {
  if (isNamedWorktree(lookups, path)) return path;
  const root = worktreeContaining(worktrees, path)?.path;
  return root === undefined ? path : trimmedPath(root);
}
