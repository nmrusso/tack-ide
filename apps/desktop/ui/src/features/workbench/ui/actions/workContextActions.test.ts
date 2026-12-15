import { describe, expect, it } from "vitest";
import { useProjectsStore, useWorkContextStore } from "@/features/projects";
import { alpha, beta } from "@/features/projects/testing";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { activeContext } from "../stores/activeContext";
import { showWorktree } from "./workContextActions";

const WORKTREE = "/work/alpha/.worktrees/x";
const sessions = useSessionsStore.getState;

/** a1 in alpha, b1 in beta (active). */
function seed(): void {
  useProjectsStore.setState({ projects: [alpha, beta], activeProjectId: beta.id });
  sessions().upsert(session("a1", { projectId: alpha.id, cwd: alpha.root }));
  sessions().upsert(session("b1", { projectId: beta.id, cwd: beta.root, tabOrder: 1 }));
  sessions().activate("b1");
}

describe("showWorktree (a worktree in the palette)", () => {
  it("shows the project's first session and pins the worktree under it", () => {
    seed();

    showWorktree(alpha.id, WORKTREE);

    expect(sessions().activeId).toBe("a1");
    expect(useWorkContextStore.getState().pinned[alpha.id]).toEqual({ path: WORKTREE, sessionId: "a1", agentId: null });
    expect(activeContext()).toMatchObject({ cwd: WORKTREE, pinned: true });
  });

  it("counts under the selection it was made under, and not under another one", () => {
    seed();
    showWorktree(alpha.id, WORKTREE);

    sessions().activate("b1");
    sessions().activate("a1");
    expect(activeContext()).toMatchObject({ cwd: WORKTREE, pinned: true });

    useWorkContextStore.getState().pin(alpha.id, { path: WORKTREE, sessionId: "gone", agentId: null });
    expect(activeContext()).toMatchObject({ cwd: alpha.root, pinned: false });
  });
});
