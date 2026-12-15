import { describe, expect, it } from "vitest";
import { useAgentsStore } from "@/features/agents/ui/stores/agentsStore";
import { agentRun } from "@/features/agents/domain/agentRuns.fixtures";
import { useRightPanelStore } from "@/features/layout";
import { useProjectsStore, useWorkContextStore } from "@/features/projects";
import { alpha, beta } from "@/features/projects/testing";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { showSession, showSubagent } from "./showActions";

const WORKTREE = "/work/alpha/.worktrees/x";
const sessions = useSessionsStore.getState;
const agents = useAgentsStore.getState;
const picked = () => useWorkContextStore.getState().pinned[alpha.id];

/** a1 in alpha (active, with subagent x), b1 in beta; a worktree of alpha picked under a1. */
function seed(): void {
  useProjectsStore.setState({ projects: [alpha, beta], activeProjectId: alpha.id });
  sessions().upsert(session("a1", { projectId: alpha.id }));
  sessions().upsert(session("b1", { projectId: beta.id, tabOrder: 1 }));
  sessions().activate("a1");
  useAgentsStore.setState({ runs: { a1: [agentRun({ id: "x", sessionId: "a1" })] } });
  useWorkContextStore.getState().pin(alpha.id, { path: WORKTREE, sessionId: "a1", agentId: null });
}

describe("showSession (a click on a session's row, a palette entry, a request, a plan, a run)", () => {
  it("drops a picked worktree and the subagent selection even on the same session", () => {
    seed();
    agents().select("a1", "x");

    showSession("a1");

    expect(picked()).toBeUndefined();
    expect(agents().selected).toBeNull();
    expect(sessions().activeId).toBe("a1");
  });

  it("switches the project, its terminal taking the keyboard", () => {
    seed();
    const before = sessions().focusRequest;

    showSession("b1");

    expect(sessions().activeId).toBe("b1");
    expect(useProjectsStore.getState().activeProjectId).toBe(beta.id);
    expect(sessions().focusRequest).toBe(before + 1);
  });
});

describe("showSubagent (a click on a subagent's row)", () => {
  it("selects it under its session, drops a picked worktree and brings the Subagents tab to the front", () => {
    seed();
    useRightPanelStore.getState().setTabs(["changes", "subagents"]);
    sessions().activate("b1");

    showSubagent("a1", "x");

    expect(sessions().activeId).toBe("a1");
    expect(agents().selected).toEqual({ sessionId: "a1", agentId: "x" });
    expect(picked()).toBeUndefined();
    expect(useRightPanelStore.getState().layout.groups[0]?.active).toBe("subagents");
  });
});
