import { usePushedChanges } from "@/features/changes";
import { useProjectWorktrees } from "@/features/projects";
import type { PullRequest, PullRequestStatus } from "@/features/pulls/domain/types";
import { isSamePath, joinPath, trimmedPath } from "@/shared/lib/paths";

/**
 * What a pull request's branch has as pushed, and how far the local branch is from it. Read in the worktree
 * at `root`; once that one was removed, in the project's main one when it is of the same repository
 * (they share the refs).
 */
function usePushed(
  projectId: string,
  root: string,
  repo: PullRequest["repo"],
  { headBranch, baseBranch, headCommit }: PullRequestStatus,
  withFiles: boolean,
) {
  const worktrees = useProjectWorktrees(projectId);
  const isListed = worktrees.some((worktree) => isSamePath(worktree.path, root));
  const main = worktrees.find((worktree) => worktree.isMain)?.path;
  const directory =
    !isListed && main !== undefined && isSamePath(repo, joinPath(main, ".git")) ? trimmedPath(main) : root;
  return { directory, pushed: usePushedChanges({ directory, branch: headBranch, base: baseBranch, headCommit, withFiles }) };
}

/** The files of a pull request as pushed, and how far the local branch is from it (`usePushed`). */
export function usePushedFiles(projectId: string, root: string, repo: PullRequest["repo"], status: PullRequestStatus) {
  return usePushed(projectId, root, repo, status, true);
}

/** How far the local branch is from a pull request, without its files: half the work. */
export function usePushState(projectId: string, root: string, repo: PullRequest["repo"], status: PullRequestStatus) {
  return usePushed(projectId, root, repo, status, false).pushed?.view;
}
