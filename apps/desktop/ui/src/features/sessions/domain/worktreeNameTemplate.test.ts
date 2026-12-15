import { describe, expect, it } from "vitest";
import { worktreeNameFrom } from "./worktreeNameTemplate";

describe("worktree name from the project's template", () => {
  it("fills {session} with the session's name as a branch-safe slug, and {provider}", () => {
    expect(worktreeNameFrom("{session}", "Fix login", "claude")).toBe("fix-login");
    expect(worktreeNameFrom("{provider}-{session}", "  API: v2!  ", "codex")).toBe("codex-api-v2");
  });

  it("is empty while the template needs a session name the user has not given (the backend names it)", () => {
    expect(worktreeNameFrom("wt-{session}", "  ", "claude")).toBe("");
    expect(worktreeNameFrom("wt-{provider}", "", "claude")).toBe("wt-claude");
  });

  it("keeps at most 64 characters", () => {
    expect(worktreeNameFrom("{session}", "a".repeat(80), "claude")).toHaveLength(64);
  });
});
