import type { PullRequestStatus } from "./types";

/**
 * What a pull request asks of the user, in the order a list shows them:
 *
 * - `attention`: open, with failing checks, changes requested, unresolved threads or conflicts;
 * - `ready`: open, not a draft, nothing above, its checks passed (or it has none) and its review approved
 *   (or its repository asks for none): it can be merged;
 * - `progress`: the rest of the open ones (checks running, a review still missing, a draft);
 * - `settled`: merged or closed.
 */
export type PullRequestGroup = "attention" | "ready" | "progress" | "settled";

export const PULL_REQUEST_GROUPS: readonly PullRequestGroup[] = ["attention", "ready", "progress", "settled"];

type Judged = Pick<PullRequestStatus, "state" | "isDraft" | "checksSummary" | "reviewDecision" | "unresolvedThreads" | "mergeable">;

/** Why an open pull request needs the user. */
export type AttentionReason = "checks" | "threads" | "conflicts" | "review";

/** What an open pull request asks of the user, in the order it is told; empty when nothing. */
export function attentionReasons(status: Omit<Judged, "state" | "isDraft">): AttentionReason[] {
  const needs: Record<AttentionReason, boolean> = {
    checks: status.checksSummary.state === "failing",
    threads: (status.unresolvedThreads ?? 0) > 0,
    conflicts: status.mergeable === "conflicting",
    review: status.reviewDecision === "changesRequested",
  };
  return (["checks", "threads", "conflicts", "review"] as const).filter((reason) => needs[reason]);
}

function isReady(status: Judged): boolean {
  return (
    !status.isDraft &&
    status.checksSummary.state !== "pending" &&
    (status.reviewDecision === "approved" || status.reviewDecision === null)
  );
}

export function pullRequestGroup(status: Judged): PullRequestGroup {
  if (status.state !== "open") return "settled";
  if (attentionReasons(status).length > 0) return "attention";
  return isReady(status) ? "ready" : "progress";
}

/** The order inside a group: the newest pull request first (by its number, which never changes). */
export function comparePullRequests(a: Pick<PullRequestStatus, "number" | "url">, b: Pick<PullRequestStatus, "number" | "url">): number {
  return b.number - a.number || a.url.localeCompare(b.url);
}
