import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ChangesUpdatedEvent, PushedChangesView_Serialize } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import { fileChange, pushedChanges, rejection } from "@/features/changes/domain/changes.fixtures";
import { pushedDiff } from "@/features/changes/domain/diffSources";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { PUSHED_REFRESH_DELAY_MS, pushedKey, usePushedChangesStore } from "./pushedChangesStore";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => ({
  isChangesCommandError: (await importOriginal<typeof api>()).isChangesCommandError,
  listPushedChanges: vi.fn(),
}));

const BRANCH = { directory: "/work/alpha/src", branch: "feature", base: "main", headCommit: "p1", withFiles: true };
const KEY = pushedKey(BRANCH);
const store = () => usePushedChangesStore.getState();
const updated = (root: string, ...reasons: ChangesUpdatedEvent["reasons"]): ChangesUpdatedEvent => ({
  root,
  repository: "/work/alpha/.git",
  reasons: reasons.length > 0 ? reasons : ["refs"],
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.mocked(api.listPushedChanges).mockResolvedValue(pushedChanges());
});

afterEach(() => {
  vi.useRealTimers();
});

describe("what was pushed", () => {
  it("keeps what is shown while the branch is read again for another last commit", async () => {
    await store().load(BRANCH);
    const newer = { ...BRANCH, headCommit: "p2" };
    const reading = store().load(newer);
    expect(store().entries[KEY]).toMatchObject({ state: "loading", view: { head: "p1" } });
    vi.mocked(api.listPushedChanges).mockResolvedValue(pushedChanges({ isOutdated: true }));
    await reading;
    expect(api.listPushedChanges).toHaveBeenLastCalledWith(newer);
  });

  it("words a failure by its kind and shows nothing stale with it", async () => {
    await store().load(BRANCH);
    vi.mocked(api.listPushedChanges).mockRejectedValueOnce(rejection("needsTrust"));
    await store().load(BRANCH);
    expect(store().entries[KEY]).toMatchObject({ state: "failed", view: null, error: "needsTrust" });
  });

  it("reads again once after a burst of news about its worktree, and only while a view shows it", async () => {
    const stop = store().follow(BRANCH);
    await store().load(BRANCH);
    store().handleChangesUpdated(updated("/work/other"));
    store().handleChangesUpdated(updated("/work/alpha"));
    store().handleChangesUpdated(updated("/work/alpha"));
    await vi.advanceTimersByTimeAsync(PUSHED_REFRESH_DELAY_MS);
    expect(api.listPushedChanges).toHaveBeenCalledTimes(2);

    stop();
    store().handleChangesUpdated(updated("/work/alpha"));
    await vi.advanceTimersByTimeAsync(PUSHED_REFRESH_DELAY_MS);
    expect(api.listPushedChanges).toHaveBeenCalledTimes(2);
  });

  it("is not read again for a file being written, only for what can move a commit or when asked", async () => {
    store().follow(BRANCH);
    await store().load(BRANCH);
    const announce = async (...reasons: ChangesUpdatedEvent["reasons"]) => {
      store().handleChangesUpdated(updated("/work/alpha", ...reasons));
      await vi.advanceTimersByTimeAsync(PUSHED_REFRESH_DELAY_MS);
    };

    for (let write = 0; write < 5; write += 1) await announce("workingTree");
    await announce("index", "workingTree");
    expect(api.listPushedChanges).toHaveBeenCalledTimes(1);

    await announce("head");
    await announce("workingTree", "refs");
    await announce("onDemand");
    expect(api.listPushedChanges).toHaveBeenCalledTimes(4);
  });

  it("never has two reads at once: news during a slow one is one more read after it, of the last commit asked for", async () => {
    let answer: (view: PushedChangesView_Serialize) => void = () => undefined;
    vi.mocked(api.listPushedChanges).mockReturnValueOnce(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    store().follow(BRANCH);
    void store().load(BRANCH);
    const newer = { ...BRANCH, headCommit: "p2" };
    void store().load(newer);
    for (let news = 0; news < 3; news += 1) {
      store().handleChangesUpdated(updated("/work/alpha/src"));
      await vi.advanceTimersByTimeAsync(PUSHED_REFRESH_DELAY_MS);
    }
    expect(api.listPushedChanges).toHaveBeenCalledTimes(1);

    answer(pushedChanges());
    await vi.advanceTimersByTimeAsync(0);
    expect(api.listPushedChanges).toHaveBeenCalledTimes(2);
    expect(api.listPushedChanges).toHaveBeenLastCalledWith(newer);
    expect(store().entries[KEY]).toMatchObject({ state: "loaded", branch: newer });
  });

  it("keeps how a branch stands apart from its files", async () => {
    await store().load(BRANCH);
    await store().load({ ...BRANCH, withFiles: false });
    expect(Object.keys(store().entries)).toHaveLength(2);
  });

  it("forgets what no view shows when a session closes", async () => {
    const other = { ...BRANCH, branch: "other" };
    store().follow(BRANCH);
    await store().load(BRANCH);
    await store().load(other);
    announceSessionClosed("s-1");
    expect(Object.keys(store().entries)).toEqual([KEY]);
  });
});

describe("the diff of a pushed file", () => {
  it("is where the branch left its base against its last pushed commit, never the disk", () => {
    const view = pushedChanges();
    expect(pushedDiff(view, fileChange("a.ts", "renamed", { previousPath: "b.ts" }))).toMatchObject({
      group: "pushed",
      left: { directory: "/work/alpha", path: "b.ts", revision: "mb1" },
      right: { directory: "/work/alpha", path: "a.ts", revision: "p1" },
    });
    expect(pushedDiff(view, fileChange("a.ts", "added")).left).toBeNull();
    expect(pushedDiff(view, fileChange("a.ts", "deleted")).right).toBeNull();
  });
});
