import { describe, expect, it } from "vitest";
import { sessionLocationOf, sessionWorktreeOf } from "./sessionLocation";

const ROOT = "/work/app";
const FEAT = `${ROOT}/.claude/worktrees/feat`;
const FIX = `${ROOT}/.claude/worktrees/fix`;

describe("the worktree a session works in", () => {
  it("is the worktree it last moved into, while it is back in the main checkout", () => {
    const session = { cwd: ROOT, activeWorktree: ROOT, workWorktree: FEAT };

    expect(sessionWorktreeOf(session, { cwd: ROOT })).toBe(FEAT);
    expect(sessionLocationOf(session, { cwd: ROOT })).toBe(ROOT);
  });

  it("is where it works when it never moved into one", () => {
    expect(sessionWorktreeOf({ cwd: ROOT }, undefined)).toBe(ROOT);
    expect(sessionWorktreeOf({ cwd: ROOT, activeWorktree: FIX, workWorktree: null }, undefined)).toBe(FIX);
  });
});
