import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ChangeSetView_Serialize } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import {
  changeSet,
  comparison,
  featureWorktree,
  fileChange,
  mainWorktree,
  overview,
  rejection,
} from "../../domain/changes.fixtures";
import { useChangesStore } from "./changesStore";
import { committedDiff, onBranchDiff, onDiskDiff, uncommittedDiff } from "../../domain/diffSources";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isChangesCommandError: actual.isChangesCommandError,
    listChanges: vi.fn(),
    readFileAtRevision: vi.fn(),
    setBaseBranch: vi.fn(),
    listWorktreeChanges: vi.fn(),
    compareWorktrees: vi.fn(),
    refreshChanges: vi.fn(),
    onChangesUpdated: vi.fn(),
  };
});

const store = () => useChangesStore.getState();

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => {
    resolve = r;
  });
  return { promise, resolve };
}

beforeEach(() => {
  vi.mocked(api.listChanges).mockResolvedValue(changeSet());
  vi.mocked(api.refreshChanges).mockResolvedValue(undefined);
  vi.mocked(api.setBaseBranch).mockResolvedValue(undefined);
  vi.mocked(api.listWorktreeChanges).mockResolvedValue(overview());
  vi.mocked(api.compareWorktrees).mockResolvedValue(comparison());
  vi.mocked(api.readFileAtRevision).mockResolvedValue({ kind: "text", text: "x" });
});

describe("changes store: the worktree's changes", () => {
  it("loads the changes of the directory it is shown", async () => {
    const changes = changeSet({ uncommitted: [fileChange("a.ts")], onBranch: [fileChange("b.ts", "added")] });
    vi.mocked(api.listChanges).mockResolvedValueOnce(changes);

    store().show("/work/alpha");
    expect(store().changesStatus).toBe("loading");
    await flushPromises();

    expect(api.listChanges).toHaveBeenCalledWith("/work/alpha");
    expect(store().changesStatus).toBe("ready");
    expect(store().changes).toEqual(changes);
  });

  it("tells a folder outside git apart from other failures", async () => {
    vi.mocked(api.listChanges).mockRejectedValueOnce(rejection("notAGitRepository"));
    store().show("/work/plain");
    await flushPromises();
    expect(store().changesStatus).toBe("failed");
    expect(store().changesError).toBe("notAGitRepository");

    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listChanges).mockRejectedValueOnce(new Error("ipc broke"));
    await store().loadChanges();
    expect(store().changesError).toBe("unexpected");
  });

  it("drops an answer for a directory it no longer shows", async () => {
    const slow = deferred<ChangeSetView_Serialize>();
    vi.mocked(api.listChanges)
      .mockReturnValueOnce(slow.promise)
      .mockResolvedValueOnce(changeSet({ root: "/work/beta" }));

    store().show("/work/alpha");
    store().show("/work/beta");
    await flushPromises();
    slow.resolve(changeSet({ root: "/work/alpha" }));
    await flushPromises();

    expect(store().directory).toBe("/work/beta");
    expect(store().changes?.root).toBe("/work/beta");
  });

  it("forgets everything when no directory is shown", async () => {
    store().show("/work/alpha");
    await flushPromises();
    store().show(null);

    expect(store().changes).toBeNull();
    expect(store().changesStatus).toBe("idle");
    expect(api.listChanges).toHaveBeenCalledTimes(1);
  });

  it("refresh announces the change; the announcement reloads every view of that worktree", async () => {
    store().show("/work/alpha");
    await flushPromises();

    await store().refresh();
    expect(api.refreshChanges).toHaveBeenCalledWith("/work/alpha");
    expect(api.listChanges).toHaveBeenCalledTimes(1);

    store().handleChangesUpdated({ root: "/work/other", repository: "/work/other/.git", reasons: ["workingTree"] });
    expect(api.listChanges).toHaveBeenCalledTimes(1);
    store().handleChangesUpdated({ root: "/work/alpha", repository: "/work/alpha/.git", reasons: ["workingTree"] });
    await flushPromises();
    expect(api.listChanges).toHaveBeenCalledTimes(2);
  });

  it("an announcement while the first read is in flight reads again (the list is never stale)", async () => {
    const first = deferred<ChangeSetView_Serialize>();
    vi.mocked(api.listChanges).mockReturnValueOnce(first.promise);
    store().show("/work/alpha/src");

    vi.mocked(api.listChanges).mockResolvedValueOnce(changeSet({ uncommitted: [fileChange("fresh.ts")] }));
    store().handleChangesUpdated({ root: "/work/alpha", repository: "/work/alpha/.git", reasons: ["workingTree"] });
    first.resolve(changeSet({ uncommitted: [fileChange("stale.ts")] }));
    await flushPromises();

    expect(api.listChanges).toHaveBeenCalledTimes(2);
    expect(store().changes?.uncommitted.map((f) => f.path)).toEqual(["fresh.ts"]);
  });

  it("refresh reads again directly when there is nothing to announce (not a repository)", async () => {
    vi.mocked(api.listChanges).mockRejectedValueOnce(rejection("notAGitRepository"));
    store().show("/work/plain");
    await flushPromises();

    await store().refresh();

    expect(api.refreshChanges).not.toHaveBeenCalled();
    expect(api.listChanges).toHaveBeenCalledTimes(2);
    expect(store().changesStatus).toBe("ready");
  });

  it("sets the base branch and reads the changes against it", async () => {
    store().show("/work/alpha");
    await flushPromises();
    vi.mocked(api.listChanges).mockResolvedValueOnce(changeSet({ base: "develop" }));

    await expect(store().setBaseBranch("develop")).resolves.toBe(true);

    expect(api.setBaseBranch).toHaveBeenCalledWith("/work/alpha", "develop");
    expect(store().changes?.base).toBe("develop");
    expect(store().baseBranchError).toBeNull();
  });

  it("keeps the base branch and says why when it cannot be set", async () => {
    store().show("/work/alpha");
    await flushPromises();
    vi.mocked(api.setBaseBranch).mockRejectedValueOnce(rejection("notFound"));

    await expect(store().setBaseBranch("nope")).resolves.toBe(false);

    expect(store().baseBranchError).toBe("notFound");
    expect(store().changes?.base).toBe("main");
  });
});

describe("changes store: overview and compare", () => {
  it("loads the repository overview when that view opens, and picks two worktrees to compare", async () => {
    store().show("/work/alpha");
    await flushPromises();

    store().setView("overview");
    await flushPromises();

    expect(api.listWorktreeChanges).toHaveBeenCalledWith("/work/alpha");
    expect(store().overviewStatus).toBe("ready");
    expect(store().compareLeft).toBe(mainWorktree.root);
    expect(store().compareRight).toBe(featureWorktree.root);
  });

  it("compares the picked worktrees", async () => {
    store().show("/work/alpha");
    store().setView("compare");
    await flushPromises();

    store().pickCompare("left", featureWorktree.root);
    store().pickCompare("right", mainWorktree.root);
    await store().compare();

    expect(api.compareWorktrees).toHaveBeenCalledWith(featureWorktree.root, mainWorktree.root);
    expect(store().comparisonStatus).toBe("ready");
    expect(store().comparison).toEqual(comparison());
  });

  it("does not compare a worktree with itself", async () => {
    store().show("/work/alpha");
    store().setView("compare");
    await flushPromises();
    store().pickCompare("right", mainWorktree.root);

    await store().compare();

    expect(api.compareWorktrees).not.toHaveBeenCalled();
  });

  it("reloads the overview when its repository changes", async () => {
    store().show("/work/alpha");
    store().setView("overview");
    await flushPromises();

    store().handleChangesUpdated({ root: featureWorktree.root, repository: "/work/alpha/.git", reasons: ["workingTree"] });
    await flushPromises();

    expect(api.listWorktreeChanges).toHaveBeenCalledTimes(2);
  });
});

describe("changes store: diffs", () => {
  it("opens the uncommitted diff of a file by its path (an editor gutter marker)", async () => {
    const file = fileChange("src/a.ts");
    vi.mocked(api.listChanges).mockResolvedValueOnce(changeSet({ uncommitted: [fileChange("b.ts"), file] }));

    const opened = await store().openFileDiff("/work/alpha/src", "src/a.ts");

    expect(opened).toBe(true);
    expect(api.listChanges).toHaveBeenCalledWith("/work/alpha/src");
    expect(store().diff?.source).toEqual(uncommittedDiff(changeSet(), file));
  });

  it("opens nothing for a file without uncommitted changes", async () => {
    vi.mocked(api.listChanges).mockResolvedValueOnce(changeSet({ uncommitted: [fileChange("b.ts")] }));

    expect(await store().openFileDiff("/work/alpha", "src/a.ts")).toBe(false);
    vi.mocked(api.listChanges).mockRejectedValueOnce(rejection("notAGitRepository"));
    expect(await store().openFileDiff("/plain", "a.ts")).toBe(false);
    expect(store().diff).toBeNull();
  });

  it("opens an uncommitted diff: HEAD on the left, the file on disk on the right", async () => {
    const changes = changeSet();
    const file = fileChange("src/a.ts");
    vi.mocked(api.readFileAtRevision)
      .mockResolvedValueOnce({ kind: "text", text: "old" })
      .mockResolvedValueOnce({ kind: "text", text: "new" });

    await store().openDiff(uncommittedDiff(changes, file));

    expect(api.readFileAtRevision).toHaveBeenNthCalledWith(1, "/work/alpha", "src/a.ts", "h1");
    expect(api.readFileAtRevision).toHaveBeenNthCalledWith(2, "/work/alpha", "src/a.ts", null);
    expect(store().diff).toMatchObject({
      status: "ready",
      left: { kind: "text", text: "old" },
      right: { kind: "text", text: "new" },
    });
  });

  it("does not read the side an added or deleted file does not have", async () => {
    await store().openDiff(uncommittedDiff(changeSet(), fileChange("new.ts", "added")));

    expect(api.readFileAtRevision).toHaveBeenCalledTimes(1);
    expect(api.readFileAtRevision).toHaveBeenCalledWith("/work/alpha", "new.ts", null);
    expect(store().diff?.left).toEqual({ kind: "missing" });
  });

  it("reads each side from the right place for every group", () => {
    const renamed = fileChange("src/new.ts", "renamed", { previousPath: "src/old.ts" });

    expect(onBranchDiff(changeSet(), renamed)).toMatchObject({
      left: { directory: "/work/alpha", path: "src/old.ts", revision: "mb1" },
      right: { directory: "/work/alpha", path: "src/new.ts", revision: "h1" },
    });
    expect(onBranchDiff(changeSet({ mergeBase: null }), renamed).left).toBeNull();
    expect(committedDiff(comparison(), renamed)).toMatchObject({
      left: { directory: mainWorktree.root, path: "src/old.ts", revision: "h0" },
      right: { directory: mainWorktree.root, path: "src/new.ts", revision: "h1" },
    });
    expect(onDiskDiff(comparison(), renamed)).toMatchObject({
      left: { directory: mainWorktree.root, path: "src/old.ts", revision: null },
      right: { directory: featureWorktree.root, path: "src/new.ts", revision: null },
    });
    expect(uncommittedDiff(changeSet({ head: null }), fileChange("a.ts")).left).toBeNull();
  });

  it("says why a diff cannot be read", async () => {
    vi.mocked(api.readFileAtRevision).mockRejectedValueOnce(rejection("inaccessible"));

    await store().openDiff(uncommittedDiff(changeSet(), fileChange("a.ts")));

    expect(store().diff).toMatchObject({ status: "failed", error: "inaccessible" });
  });

  it("reloads the open diff when its worktree changes, keeping what it shows meanwhile", async () => {
    await store().openDiff(uncommittedDiff(changeSet(), fileChange("a.ts")));
    vi.mocked(api.readFileAtRevision).mockResolvedValue({ kind: "text", text: "agent wrote this" });

    store().handleChangesUpdated({ root: "/work/alpha", repository: "/work/alpha/.git", reasons: ["workingTree"] });
    expect(store().diff?.right).toEqual({ kind: "text", text: "x" });
    await flushPromises();

    expect(store().diff?.right).toEqual({ kind: "text", text: "agent wrote this" });
  });

  it("closes the diff and remembers the layout chosen", async () => {
    await store().openDiff(uncommittedDiff(changeSet(), fileChange("a.ts")));
    expect(store().diffMode).toBe("split");

    store().setDiffMode("unified");
    store().closeDiff();

    expect(store().diff).toBeNull();
    expect(store().diffMode).toBe("unified");
  });
});
