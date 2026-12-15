import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/pulls/adapters/pullsApi";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { resetStores } from "@/shared/testing/resetStores";
import { pullRequest, pullStatus } from "../../domain/pullRequests.fixtures";
import { pullRequestAt } from "@/features/pulls/domain/pullLookups";
import type { PullRequest } from "@/features/pulls/domain/types";
import { usePullsStore } from "./pullsStore";

vi.mock("@/features/pulls/adapters/pullsApi", async (importOriginal) =>
  (await import("@/features/pulls/adapters/pullsApi.fake")).mockPullsApi(importOriginal),
);

const FEATURE = "/work/alpha/.claude/worktrees/feature";
const OTHER = "/work/alpha/.claude/worktrees/other";

const at = (path: string) => pullRequestAt(usePullsStore.getState(), path);

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

beforeEach(() => {
  vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest());
  vi.mocked(api.refreshPullRequest).mockResolvedValue(pullRequest());
});

describe("pulls store", () => {
  it("asks once per worktree, however many rows want it", async () => {
    const store = usePullsStore.getState();
    store.ensure(FEATURE);
    store.ensure(FEATURE);
    await vi.waitFor(() => {
      expect(at(FEATURE)?.status?.number).toBe(42);
    });
    usePullsStore.getState().ensure(FEATURE);

    expect(api.pullRequestFor).toHaveBeenCalledTimes(1);
    expect(api.pullRequestFor).toHaveBeenCalledWith(FEATURE);
  });

  it("knows nothing to show on the default branch (null)", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(null);

    usePullsStore.getState().ensure(FEATURE);

    await vi.waitFor(() => {
      expect(usePullsStore.getState().byPath[FEATURE]).toEqual({ state: "known", key: null });
    });
    expect(at(FEATURE)).toBeNull();
  });

  it("follows pull-request-changed for every worktree it names, even one never asked about", async () => {
    usePullsStore.getState().ensure(FEATURE);
    await vi.waitFor(() => {
      expect(at(FEATURE)).not.toBeUndefined();
    });

    usePullsStore.getState().apply(
      pullRequest({
        worktrees: [FEATURE, OTHER],
        status: pullStatus({ checks: [], reviewDecision: "approved" }),
      }),
    );

    expect(at(FEATURE)?.status?.reviewDecision).toBe("approved");
    expect(at(OTHER)?.status?.reviewDecision).toBe("approved");
  });

  it("lets a worktree that left the branch be asked again", () => {
    usePullsStore.getState().apply(pullRequest({ worktrees: [FEATURE, OTHER] }));
    expect(at(OTHER)?.status?.number).toBe(42);

    usePullsStore.getState().apply(pullRequest({ worktrees: [FEATURE] }));

    expect(usePullsStore.getState().byPath[OTHER]).toBeUndefined();
    expect(at(FEATURE)?.status?.number).toBe(42);
  });

  it("keeps the news heard while a lookup was in flight", async () => {
    const answer = deferred<PullRequest | null>();
    vi.mocked(api.pullRequestFor).mockReturnValue(answer.promise);

    usePullsStore.getState().ensure(FEATURE);
    usePullsStore.getState().apply(pullRequest({ status: pullStatus({ title: "newer" }) }));
    answer.resolve(pullRequest({ status: pullStatus({ title: "older" }) }));

    await vi.waitFor(() => {
      expect(usePullsStore.getState().byPath[FEATURE]?.state).toBe("known");
    });
    expect(at(FEATURE)?.status?.title).toBe("newer");
  });

  it("marks a failed lookup without asking again by itself", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.pullRequestFor).mockRejectedValue({ kind: "gitFailed", message: "boom" });

    usePullsStore.getState().ensure(FEATURE);
    await vi.waitFor(() => {
      expect(usePullsStore.getState().byPath[FEATURE]?.state).toBe("failed");
    });
    usePullsStore.getState().ensure(FEATURE);

    expect(api.pullRequestFor).toHaveBeenCalledTimes(1);
    expect(usePullsStore.getState().byPath[FEATURE]?.error).toBe("gitFailed");
  });

  it("refreshes on demand and says so while it does", async () => {
    const answer = deferred<PullRequest | null>();
    vi.mocked(api.refreshPullRequest).mockReturnValue(answer.promise);

    const done = usePullsStore.getState().refresh(FEATURE);
    expect(usePullsStore.getState().refreshing[FEATURE]).toBe(true);
    answer.resolve(pullRequest({ status: pullStatus({ number: 7 }) }));
    await done;

    expect(api.refreshPullRequest).toHaveBeenCalledWith(FEATURE);
    expect(usePullsStore.getState().refreshing[FEATURE]).toBeUndefined();
    expect(at(FEATURE)?.status?.number).toBe(7);
  });

  it("forgets, when a session closes, the lookups no view follows any more", async () => {
    const stop = usePullsStore.getState().follow(FEATURE);
    usePullsStore.getState().ensure(FEATURE);
    usePullsStore.getState().ensure(OTHER);
    await vi.waitFor(() => {
      expect(usePullsStore.getState().byPath[OTHER]?.state).toBe("known");
    });
    usePullsStore.getState().apply(pullRequest({ branch: "gone", worktrees: ["/work/alpha/.claude/worktrees/gone"] }));

    announceSessionClosed("s-1");

    expect(Object.keys(usePullsStore.getState().byPath)).toEqual([FEATURE]);
    expect(Object.keys(usePullsStore.getState().byBranch)).toHaveLength(1);
    expect(at(FEATURE)?.status?.number).toBe(42);

    stop();
    announceSessionClosed("s-2");

    expect(usePullsStore.getState().byPath).toEqual({});
    expect(usePullsStore.getState().byBranch).toEqual({});
  });

  it("drops a lookup forgotten while it runs, and asks again when shown again", async () => {
    const answer = deferred<PullRequest | null>();
    vi.mocked(api.pullRequestFor).mockReturnValueOnce(answer.promise);

    usePullsStore.getState().ensure(FEATURE);
    announceSessionClosed("s-1");
    answer.resolve(pullRequest({ status: pullStatus({ title: "late" }) }));
    await answer.promise;

    expect(usePullsStore.getState().byPath[FEATURE]).toBeUndefined();
    usePullsStore.getState().ensure(FEATURE);
    await vi.waitFor(() => {
      expect(at(FEATURE)?.status?.number).toBe(42);
    });
    expect(api.pullRequestFor).toHaveBeenCalledTimes(2);
  });

  it("starts over on resetStores(): a lookup running before it does not write, news before it is not newer", async () => {
    const answer = deferred<PullRequest | null>();
    vi.mocked(api.pullRequestFor).mockReturnValueOnce(answer.promise);
    usePullsStore.getState().ensure(FEATURE);
    usePullsStore.getState().apply(pullRequest({ worktrees: [OTHER], status: pullStatus({ title: "before" }) }));

    resetStores();
    answer.resolve(pullRequest({ status: pullStatus({ title: "stale" }) }));
    await answer.promise;

    expect(usePullsStore.getState().byPath).toEqual({});
    vi.mocked(api.pullRequestFor).mockResolvedValueOnce(pullRequest({ status: pullStatus({ title: "fresh" }) }));
    usePullsStore.getState().ensure(FEATURE);
    await vi.waitFor(() => {
      expect(at(FEATURE)?.status?.title).toBe("fresh");
    });
  });
});
