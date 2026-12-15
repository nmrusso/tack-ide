import { describe, expect, it } from "vitest";
import { projectPullRequests, type PullRequestWorker } from "./projectPullRequests";
import { branchKey, type PullLookup } from "./pullLookups";
import { pullRequest, pullStatus } from "./pullRequests.fixtures";
import type { PullRequest } from "./types";

const worker = (path: string, agentId: string | null = null, isActive = true): PullRequestWorker => ({ sessionId: "s-1", agentId, isActive, path });

function known(...views: PullRequest[]) {
  const byBranch: Record<string, PullRequest> = {};
  const byPath: Record<string, PullLookup> = {};
  for (const view of views) {
    byBranch[branchKey(view)] = view;
    for (const path of view.worktrees) byPath[path] = { state: "known", key: branchKey(view) };
  }
  return { byBranch, byPath };
}

const on = (branch: string, worktrees: string[], overrides: Partial<PullRequest> = {}) => pullRequest({ branch, worktrees, ...overrides });

describe("projectPullRequests", () => {
  it("is one entry per branch, going to the session, then to a running subagent", () => {
    const lookups = known(on("feature", ["/a", "/b"]), on("other", ["/c"], { status: pullStatus({ number: 43 }) }));
    const { groups } = projectPullRequests(
      [worker("/a", "ended", false), worker("/a", "running"), worker("/b"), worker("/c", "ended", false), worker("/c", "runs")],
      lookups,
    );

    expect(groups.map((g) => g.group)).toEqual(["progress"]);
    const [other, feature] = groups[0]?.entries ?? [];
    expect(feature?.worker).toEqual(worker("/b"));
    expect(feature?.others.map((w) => w.agentId)).toEqual(["running", "ended"]);
    expect(other?.status.number).toBe(43);
    expect(other?.worker.agentId).toBe("runs");
  });

  it("keeps the same branch of two repositories apart", () => {
    const lookups = known(on("feature", ["/a"]), on("feature", ["/b"], { repo: "/work/beta/.git" }));
    const { groups } = projectPullRequests([worker("/a"), worker("/b", "x")], lookups);
    expect(groups.flatMap((g) => g.entries)).toHaveLength(2);
  });

  it("puts the groups in order and leaves the empty ones out", () => {
    const lookups = known(
      on("merged", ["/m"], { status: pullStatus({ state: "merged" }) }),
      on("red", ["/r"], { status: pullStatus({ mergeable: "conflicting" }) }),
      on("green", ["/g"], { status: pullStatus({ reviewDecision: "approved" }) }),
    );
    const { groups } = projectPullRequests([worker("/m"), worker("/r"), worker("/g")], lookups);
    expect(groups.map((g) => g.group)).toEqual(["attention", "ready", "settled"]);
  });

  it("says what is still loading, what failed and why GitHub cannot be asked", () => {
    const lookups = known(
      on("feature", ["/a", "/a2"], { status: null, availability: "ghMissing" }),
      on("other", ["/b"], { status: null, availability: "ghMissing" }),
      on("bare", ["/n"], { status: null }),
    );
    lookups.byPath["/f"] = { state: "failed", key: null, error: "gitFailed" };
    lookups.byPath["/main"] = { state: "known", key: null };

    const all = projectPullRequests(["/a", "/b", "/n", "/f", "/main", "/asking"].map((path) => worker(path)), lookups);
    expect(all).toEqual({ groups: [], isLoading: true, unavailable: ["ghMissing"], failed: { error: "gitFailed", paths: ["/f"] } });

    expect(projectPullRequests([worker("/main"), worker("/n")], lookups)).toEqual({ groups: [], isLoading: false, unavailable: [], failed: null });
  });
});
