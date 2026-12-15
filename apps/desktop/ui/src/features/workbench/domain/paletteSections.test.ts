import { describe, expect, it } from "vitest";
import { listedWorktrees, recentFilesFirst, waitingFirst } from "./paletteSections";

/** The palette's ordering rules without React or stores (TECHNICAL.md §5, palette). */
describe("palette sections", () => {
  it("lists waiting sessions first, each group keeping the sidebar's order", () => {
    const sessions = [
      { id: "a", waiting: false },
      { id: "b", waiting: true },
      { id: "c", waiting: false },
      { id: "d", waiting: true },
    ];

    expect(waitingFirst(sessions, (s) => s.waiting).map((s) => s.id)).toEqual(["b", "d", "a", "c"]);
    expect(waitingFirst([], () => true)).toEqual([]);
  });

  it("lists the file shown last first, then the others latest opened first", () => {
    const files = [{ path: "/a" }, { path: "/b" }, { path: "/c" }];

    expect(recentFilesFirst(files, "/a").map((f) => f.path)).toEqual(["/a", "/c", "/b"]);
    expect(recentFilesFirst(files, null).map((f) => f.path)).toEqual(["/c", "/b", "/a"]);
    // The editor's list is left as it is.
    expect(files.map((f) => f.path)).toEqual(["/a", "/b", "/c"]);
  });

  it("lists the worktrees of the projects that have more than one, in the projects' order", () => {
    const alpha = { id: "alpha" };
    const beta = { id: "beta" };
    const gamma = { id: "gamma" };
    const byProject = {
      alpha: [{ path: "/alpha" }, { path: "/alpha/.worktrees/x" }],
      beta: [{ path: "/beta" }],
    };

    expect(listedWorktrees([beta, alpha, gamma], byProject)).toEqual([
      { project: alpha, worktree: { path: "/alpha" } },
      { project: alpha, worktree: { path: "/alpha/.worktrees/x" } },
    ]);
  });
});
