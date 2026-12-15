import { describe, expect, it } from "vitest";
import type { ProjectWorktree } from "./types";
import { worktreeContaining, worktreeName } from "./worktrees";

const wt = (path: string, branch: string | null, isMain = false): ProjectWorktree => ({
  path,
  branch,
  head: null,
  isMain,
  locked: false,
  prunable: false,
});
const MAIN = wt("/work/alpha", "main", true);
const FEAT = wt("/work/alpha/.claude/worktrees/feat", "feat");

describe("worktree helpers", () => {
  it("finds the deepest worktree a path is in", () => {
    expect(worktreeContaining([MAIN, FEAT], "/work/alpha/.claude/worktrees/feat/src/a.ts")).toBe(FEAT);
    expect(worktreeContaining([MAIN, FEAT], "/work/alpha/src")).toBe(MAIN);
    expect(worktreeContaining([MAIN, FEAT], "/work/alpha-old")).toBeUndefined();
  });

  it("names a worktree by its branch, else its folder", () => {
    expect(worktreeName(FEAT)).toBe("feat");
    expect(worktreeName(wt("/work/alpha/.claude/worktrees/spike", null))).toBe("spike");
  });
});
