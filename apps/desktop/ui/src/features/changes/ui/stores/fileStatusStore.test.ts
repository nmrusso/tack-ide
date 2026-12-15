import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { WorktreeFileStatusView } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import { rejection } from "../../domain/changes.fixtures";
import { REFRESH_DELAY_MS, useFileStatusStore } from "./fileStatusStore";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isChangesCommandError: actual.isChangesCommandError,
    worktreeFileStatus: vi.fn(),
  };
});

const store = () => useFileStatusStore.getState();

function status(root: string, paths: string[] = ["a.ts"]): WorktreeFileStatusView {
  return { root, entries: paths.map((path) => ({ path, status: "modified", staged: false })), truncated: false };
}

beforeEach(() => {
  vi.mocked(api.worktreeFileStatus).mockReset();
});

afterEach(() => {
  vi.useRealTimers();
});

describe("file status store", () => {
  it("loads the status of a folder, keyed by the folder asked", async () => {
    vi.mocked(api.worktreeFileStatus).mockResolvedValueOnce(status("/work/app"));

    await store().load("/work/app/src");

    const loaded = store().byDirectory["/work/app/src"];
    expect(api.worktreeFileStatus).toHaveBeenCalledWith("/work/app/src");
    expect(loaded?.view?.root).toBe("/work/app");
    expect(loaded?.decorations.files.get("/work/app/a.ts")?.decoration).toBe("modified");
    expect(loaded?.generation).toBe(1);
  });

  it("a folder outside git has no status and no colors", async () => {
    vi.mocked(api.worktreeFileStatus).mockRejectedValueOnce(rejection("notAGitRepository"));

    await store().load("/plain");

    expect(store().byDirectory["/plain"]?.view).toBeNull();
    expect(store().byDirectory["/plain"]?.decorations.files.size).toBe(0);
  });

  it("reads the status again, debounced, when its worktree's changes may be different", async () => {
    vi.useFakeTimers();
    vi.mocked(api.worktreeFileStatus).mockImplementation((directory) => Promise.resolve(status(directory)));
    await store().load("/work/app");
    await store().load("/work/other");
    vi.mocked(api.worktreeFileStatus).mockClear();

    store().handleChangesUpdated({ root: "/work/app", repository: "/work/app/.git", reasons: ["workingTree"] });
    store().handleChangesUpdated({ root: "/work/app", repository: "/work/app/.git", reasons: ["workingTree"] });
    expect(api.worktreeFileStatus).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(REFRESH_DELAY_MS);
    await flushPromises();

    expect(api.worktreeFileStatus).toHaveBeenCalledTimes(1);
    expect(api.worktreeFileStatus).toHaveBeenCalledWith("/work/app");
    expect(store().byDirectory["/work/app"]?.generation).toBe(2);
  });

  it("a folder not read yet (or outside git then) reloads when the announcement is about its worktree", async () => {
    vi.useFakeTimers();
    vi.mocked(api.worktreeFileStatus).mockRejectedValueOnce(rejection("timedOut"));
    await store().load("/work/app/src");
    vi.mocked(api.worktreeFileStatus).mockResolvedValueOnce(status("/work/app"));

    store().handleChangesUpdated({ root: "/work/app", repository: "/work/app/.git", reasons: ["workingTree"] });
    await vi.advanceTimersByTimeAsync(REFRESH_DELAY_MS);
    await flushPromises();

    expect(store().byDirectory["/work/app/src"]?.view?.root).toBe("/work/app");
  });

  it("an older answer never replaces a newer one", async () => {
    let first!: (view: WorktreeFileStatusView) => void;
    vi.mocked(api.worktreeFileStatus)
      .mockReturnValueOnce(
        new Promise((resolve) => {
          first = resolve;
        }),
      )
      .mockResolvedValueOnce(status("/work/app", ["new.ts"]));

    const older = store().load("/work/app");
    await store().load("/work/app");
    first(status("/work/app", ["old.ts"]));
    await older;

    expect(store().byDirectory["/work/app"]?.view?.entries.map((e) => e.path)).toEqual(["new.ts"]);
  });
});
