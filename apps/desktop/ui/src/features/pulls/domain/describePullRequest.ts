import type { TFunction } from "i18next";
import type { PullRequestCheck, PullRequestStatus } from "./types";
import { formatList } from "@/shared/lib/list";

/** How a pull request reads at a glance: a draft is its own state. */
export type PullRequestShownState = "open" | "draft" | "merged" | "closed";

export function shownState(status: Pick<PullRequestStatus, "state" | "isDraft">): PullRequestShownState {
  return status.state === "open" && status.isDraft ? "draft" : status.state;
}

/** Whether CI and review still matter (an open pull request, draft or not). */
export function isOpen(status: Pick<PullRequestStatus, "state">): boolean {
  return status.state === "open";
}

/** "1 failing, 2 passing": the non-zero counts, failing first; "No checks" without any. */
export function checksSummaryText(t: TFunction, language: string, summary: PullRequestStatus["checksSummary"]): string {
  const parts = [
    summary.failing > 0 ? t("pulls.checks.failing", { count: summary.failing }) : null,
    summary.pending > 0 ? t("pulls.checks.pending", { count: summary.pending }) : null,
    summary.passing > 0 ? t("pulls.checks.passing", { count: summary.passing }) : null,
    summary.skipped > 0 ? t("pulls.checks.skipped", { count: summary.skipped }) : null,
  ].filter((part) => part !== null);
  return parts.length > 0 ? formatList(parts, language, "unit") : t("pulls.badge.noChecks");
}

/** The badge's tooltip and accessible name: one line per fact. */
export function pullRequestTooltip(t: TFunction, language: string, status: PullRequestStatus): string {
  const lines: string[] = [
    t("pulls.badge.label", {
      number: status.number,
      state: t(`pulls.state.${shownState(status)}`),
      title: status.title,
    }),
  ];
  if (isOpen(status)) {
    lines.push(t("pulls.badge.checks", { summary: checksSummaryText(t, language, status.checksSummary) }));
    if (status.reviewDecision) {
      lines.push(t("pulls.badge.review", { decision: t(`pulls.review.${status.reviewDecision}`) }));
    }
    if (status.unresolvedThreads !== null && status.unresolvedThreads > 0) {
      lines.push(t("pulls.badge.threads", { count: status.unresolvedThreads }));
    }
  }
  return lines.join("\n");
}

const ORDER: Record<PullRequestCheck["state"], number> = { failing: 0, pending: 1, passing: 2, skipped: 3 };

/** Failing first, then pending, passing and skipped; by name within each. */
export function sortChecks(checks: readonly PullRequestCheck[]): PullRequestCheck[] {
  return [...checks].sort((a, b) => ORDER[a.state] - ORDER[b.state] || a.name.localeCompare(b.name));
}

function parse(time: string | null): number | null {
  if (time === null) return null;
  const ms = Date.parse(time);
  return Number.isNaN(ms) ? null : ms;
}

/** How long a check ran (ms): start to end, or start to `now` while it has no end; `null` unstarted. */
export function checkDuration(check: Pick<PullRequestCheck, "startedAt" | "completedAt">, now: number): number | null {
  const started = parse(check.startedAt);
  if (started === null) return null;
  const ended = parse(check.completedAt) ?? now;
  return Math.max(0, ended - started);
}

/** How a local branch and its pushed one stand (`PushedChangesView`). */
interface PushState {
  isOutdated: boolean;
  notPushed: number;
  notHere: number;
}

/** "2 commits not pushed, 1 commit not in this worktree"; `null` when both have the same. */
export function localCommitsText(t: TFunction, language: string, { notPushed, notHere }: Omit<PushState, "isOutdated">): string | null {
  const parts = [
    notPushed > 0 ? t("pulls.push.notPushed", { count: notPushed }) : null,
    notHere > 0 ? t("pulls.push.notHere", { count: notHere }) : null,
  ].filter((part) => part !== null);
  return parts.length > 0 ? formatList(parts, language, "unit") : null;
}

/** The same, also when GitHub has commits that were not fetched (how many is not known here). */
export function pushStateText(t: TFunction, language: string, state: PushState): string | null {
  const local = localCommitsText(t, language, state);
  const parts = [local, state.isOutdated ? t("pulls.push.outdated") : null].filter((part) => part !== null);
  return parts.length > 0 ? formatList(parts, language, "unit") : null;
}
