import { describe, expect, it, vi } from "vitest";
import type { ProjectWorktree } from "@/features/projects/domain/types";
import { useWorktreesStore } from "./worktreesStore";

vi.mock("@/features/projects/adapters/worktreesApi");

const MAIN: ProjectWorktree = { path: "/work/alpha", branch: "main", head: null, isMain: true, locked: false, prunable: false };

describe("worktrees store", () => {
  it("ignores lists of projects that are not open", () => {
    useWorktreesStore.getState().apply("p-gone", [MAIN]);
    expect(useWorktreesStore.getState().byProject).toEqual({});
  });
});
