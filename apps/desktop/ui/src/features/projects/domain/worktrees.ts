import { baseName } from "@/shared/lib/paths";
import type { ProjectWorktree } from "./types";

/** The worktree `path` is in (the deepest one: a linked worktree inside the main one wins). */
export function worktreeContaining(worktrees: readonly ProjectWorktree[], path: string): ProjectWorktree | undefined {
  let found: ProjectWorktree | undefined;
  for (const worktree of worktrees) {
    const root = worktree.path.replace(/\/$/, "");
    const inside = path === root || path.startsWith(`${root}/`);
    if (inside && (!found || root.length > found.path.length)) found = worktree;
  }
  return found;
}

/** What a worktree is called: its branch, else its folder's name. */
export function worktreeName(worktree: Pick<ProjectWorktree, "path" | "branch">): string {
  return worktree.branch ?? baseName(worktree.path);
}
