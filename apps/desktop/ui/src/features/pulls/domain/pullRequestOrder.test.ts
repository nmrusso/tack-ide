import { describe, expect, it } from "vitest";
import { check, pullStatus } from "./pullRequests.fixtures";
import { comparePullRequests, pullRequestGroup } from "./pullRequestOrder";
import type { PullRequestStatus } from "./types";

const failing = [check("test", { state: "failing" }), check("build")];
const running = [check("test", { state: "pending" }), check("build")];

describe("pullRequestGroup", () => {
  it.each<[string, Partial<PullRequestStatus>]>([
    ["failing checks", { checks: failing, reviewDecision: "approved" }],
    ["changes requested", { reviewDecision: "changesRequested" }],
    ["unresolved threads", { reviewDecision: "approved", unresolvedThreads: 1 }],
    ["conflicts", { reviewDecision: "approved", mergeable: "conflicting" }],
    ["a draft with failing checks", { checks: failing, isDraft: true }],
  ])("needs the user: %s", (_, facts) => {
    expect(pullRequestGroup(pullStatus(facts))).toBe("attention");
  });

  it.each<[string, Partial<PullRequestStatus>]>([
    ["approved and green", { reviewDecision: "approved" }],
    ["green where no review is asked for", { reviewDecision: null }],
    ["approved without checks", { reviewDecision: "approved", checks: [] }],
    ["approved, threads and conflicts not known", { reviewDecision: "approved", unresolvedThreads: null, mergeable: "unknown" }],
  ])("is ready to merge: %s", (_, facts) => {
    expect(pullRequestGroup(pullStatus(facts))).toBe("ready");
  });

  it("is in progress while its checks run, a review is missing or it is a draft", () => {
    expect(pullRequestGroup(pullStatus({ reviewDecision: "approved", checks: running }))).toBe("progress");
    expect(pullRequestGroup(pullStatus({ reviewDecision: "reviewRequired" }))).toBe("progress");
    expect(pullRequestGroup(pullStatus({ reviewDecision: "approved", isDraft: true }))).toBe("progress");
  });

  it("is settled once merged or closed, whatever was left pending", () => {
    for (const state of ["merged", "closed"] as const) {
      expect(pullRequestGroup(pullStatus({ state, checks: failing, reviewDecision: "changesRequested", unresolvedThreads: 4 }))).toBe("settled");
    }
  });
});

it("orders a group by number, the newest first, then by address", () => {
  const of = (number: number, repo = "app") => pullStatus({ number, url: `https://github.com/acme/${repo}/pull/${number}` });
  const sorted = [of(7), of(12), of(7, "api")].sort(comparePullRequests);
  expect(sorted.map((status) => status.url.slice("https://github.com/acme/".length))).toEqual(["app/pull/12", "api/pull/7", "app/pull/7"]);
});
