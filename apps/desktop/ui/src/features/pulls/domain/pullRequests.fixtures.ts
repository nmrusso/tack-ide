import type { PullRequest, PullRequestCheck, PullRequestStatus } from "./types";

/** A CI check (tests and screenshots): passing, one minute long, unless overridden. */
export function check(name: string, overrides: Partial<PullRequestCheck> = {}): PullRequestCheck {
  return {
    name,
    state: "passing",
    conclusion: "success",
    url: `https://github.com/acme/app/actions/runs/1/${name}`,
    startedAt: "2026-12-14T10:00:00Z",
    completedAt: "2026-12-14T10:01:00Z",
    ...overrides,
  };
}

/** An open pull request with its checks passing and a review required, unless overridden. */
export function pullStatus(overrides: Partial<PullRequestStatus> = {}): PullRequestStatus {
  const checks = overrides.checks ?? [check("build"), check("lint")];
  const count = (state: PullRequestCheck["state"]) => checks.filter((c) => c.state === state).length;
  const failing = count("failing");
  const pending = count("pending");
  const passing = count("passing");
  return {
    number: 42,
    title: "Show the pull request of each session",
    url: "https://github.com/acme/app/pull/42",
    state: "open",
    isDraft: false,
    headBranch: "feature",
    baseBranch: "main",
    headCommit: "p1",
    checks,
    checksSummary: {
      state: failing > 0 ? "failing" : pending > 0 ? "pending" : passing > 0 ? "passing" : "none",
      failing,
      pending,
      passing,
      skipped: count("skipped"),
      total: checks.length,
    },
    reviewDecision: "reviewRequired",
    unresolvedThreads: 0,
    mergeable: "mergeable",
    updatedAt: "2026-12-14T10:02:00Z",
    ...overrides,
  };
}

/** What the backend knows about a branch: a pull request (`pullStatus()`) unless overridden. */
export function pullRequest(overrides: Partial<PullRequest> = {}): PullRequest {
  return {
    repo: "/work/alpha/.git",
    branch: "feature",
    worktrees: ["/work/alpha/.claude/worktrees/feature"],
    status: pullStatus(),
    availability: "ok",
    ...overrides,
  };
}
