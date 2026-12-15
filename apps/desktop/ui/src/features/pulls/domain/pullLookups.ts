import type { PullsErrorKind } from "@/bindings";
import type { UiError } from "@/shared/adapters/commandError";
import type { PullRequest } from "./types";

/** Why a lookup failed: the backend's kind, or `unexpected`. */
export type PullLookupError = UiError<PullsErrorKind>["kind"];

/** What a lookup of a worktree's pull request has come to. */
export interface PullLookup {
  state: "loading" | "known" | "failed";
  /** The branch's key (`byBranch`); `null`: nothing to show (default branch, detached, outside git). */
  key: string | null;
  /** Why it failed (a `PullsCommandError` kind, else `unexpected`). */
  error?: PullLookupError;
}

/** The key of a branch's entry. */
export function branchKey(view: Pick<PullRequest, "repo" | "branch">): string {
  return `${view.repo}\u0000${view.branch}`;
}

/**
 * What a worktree shows: `undefined` while not known yet (or failed), `null` when there is nothing
 * to show, else the branch's entry.
 */
export function pullRequestAt(
  state: { byBranch: Readonly<Record<string, PullRequest>>; byPath: Readonly<Record<string, PullLookup>> },
  path: string,
): PullRequest | null | undefined {
  const lookup = state.byPath[path];
  if (lookup?.state !== "known") return undefined;
  if (lookup.key === null) return null;
  return state.byBranch[lookup.key] ?? null;
}

/**
 * Whether the backend named `path` as a worktree on the branch it shows: it is one, also once it was
 * removed and the project no longer lists it.
 */
export function isNamedWorktree(
  state: { byBranch: Readonly<Record<string, PullRequest>>; byPath: Readonly<Record<string, PullLookup>> },
  path: string,
): boolean {
  return pullRequestAt(state, path)?.worktrees.includes(path) ?? false;
}
