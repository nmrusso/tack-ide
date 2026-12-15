import type { ChangeSetView_Serialize, RepositoryOverviewView_Serialize } from "@/bindings";

/** The worktree has its base branch checked out: "on the branch" would compare the base with itself. */
export function isOnBaseBranch(changes: Pick<ChangeSetView_Serialize, "branch" | "base">): boolean {
  return changes.branch !== null && changes.branch === changes.base;
}

/** The worktrees that can be compared (their folder is there). */
export function availableRoots(overview: RepositoryOverviewView_Serialize): string[] {
  return overview.worktrees.filter((w) => w.worktree.available).map((w) => w.worktree.root);
}
