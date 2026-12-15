import { commands, events, type PullsCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { PullRequest, PullRequestChange } from "../domain/types";

/** Whether a rejection is the backend's `PullsCommandError` (`{ kind, message }`). */
export const isPullsCommandError = isCommandError<PullsCommandError["kind"]>({
  invalidInput: true,
  unknownRoot: true,
  gitFailed: true,
  internal: true,
});

/**
 * The pull request of the branch the worktree `worktreePath` is in: what is known when fresh, else
 * asked now. `null` outside git, on a detached `HEAD` or on the repository's default branch.
 */
export function pullRequestFor(worktreePath: string): Promise<PullRequest | null> {
  return commands.pullRequestFor({ worktreePath });
}

/** Asks GitHub now about the pull request of the branch `worktreePath` is on (`null` like `pullRequestFor`). */
export function refreshPullRequest(worktreePath: string): Promise<PullRequest | null> {
  return commands.refreshPullRequest({ worktreePath });
}

/** Calls `listener` on every news about a branch's pull request. Resolves to the unsubscribe function. */
export function onPullRequestChanged(listener: (change: PullRequestChange) => void): Promise<() => void> {
  return events.pullRequestChanged.listen((event) => {
    listener(event.payload);
  });
}
