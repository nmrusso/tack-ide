import { useEffect } from "react";
import type { PullRequest } from "@/features/pulls/domain/types";
import { pullRequestAt, type PullLookup } from "@/features/pulls/domain/pullLookups";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import { useProjectWorktrees } from "@/features/projects";
import { worktreeRoot } from "./worktreeRoot";

export interface PullRequestLookup {
  /** The worktree asked about (the root of the one `path` is in, when the project's worktrees are known). */
  root: string | null;
  lookup: PullLookup | undefined;
  /** `undefined`: not known yet; `null`: nothing to show. */
  view: PullRequest | null | undefined;
}

/**
 * The pull request of the branch the folder `path` is on, asked once and then kept current by
 * `pull-request-changed`. A folder inside a worktree asks as its worktree, so rows on the same
 * worktree share one answer, kept while some view shows it.
 */
export function usePullRequest(projectId: string | null | undefined, path: string | null | undefined): PullRequestLookup {
  const worktrees = useProjectWorktrees(projectId);
  const root = usePullsStore((s) => (path ? worktreeRoot(s, worktrees, path) : null));
  const lookup = usePullsStore((s) => (root === null ? undefined : s.byPath[root]));
  const view = usePullsStore((s) => (root === null ? null : pullRequestAt(s, root)));
  const missing = root !== null && lookup === undefined;

  useEffect(() => (root === null ? undefined : usePullsStore.getState().follow(root)), [root]);
  useEffect(() => {
    if (root !== null && missing) usePullsStore.getState().ensure(root);
  }, [root, missing]);

  return { root, lookup, view };
}
