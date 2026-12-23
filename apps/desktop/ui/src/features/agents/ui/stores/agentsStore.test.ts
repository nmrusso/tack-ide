import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/agents/adapters/agentsApi";
import type { AgentRun } from "@/features/agents/domain/types";
import { agentRun } from "@/features/agents/domain/agentRuns.fixtures";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { agentTitle, agentTypeOf, buildAgentTree, isAgentActive, isAgentFlagged } from "../../domain/agentRuns";
import { useAgentsStore } from "./agentsStore";

vi.mock("@/features/agents/adapters/agentsApi");

const store = () => useAgentsStore.getState();

describe("agents store", () => {
  it("loads a session's subagents in start order", async () => {
    const a = agentRun({ id: "a" });
    const b = agentRun({ id: "b" });
    vi.mocked(api.listSessionAgents).mockResolvedValue([a, b]);

    await store().load("s-1");

    expect(api.listSessionAgents).toHaveBeenCalledWith("s-1");
    expect(store().runs["s-1"]).toEqual([a, b]);
    expect(store().loadStates["s-1"]).toBe("loaded");
  });

  it("loads each session once through ensureLoaded", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([]);

    store().ensureLoaded("s-1");
    store().ensureLoaded("s-1");
    await vi.waitFor(() => {
      expect(store().loadStates["s-1"]).toBe("loaded");
    });
    store().ensureLoaded("s-1");

    expect(api.listSessionAgents).toHaveBeenCalledTimes(1);
  });

  it("marks a session whose subagents cannot be listed", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listSessionAgents).mockRejectedValue({ kind: "invalidInput", message: "bad id" });

    await store().load("s-1");

    expect(store().loadStates["s-1"]).toBe("failed");
  });

  it("applies live changes: a started run is appended, an updated one replaced by id", () => {
    const a = agentRun({ id: "a" });
    store().apply({ change: "started", sessionId: "s-1", run: a });
    store().apply({ change: "started", sessionId: "s-1", run: agentRun({ id: "b" }) });

    const busy = agentRun({
      id: "a",
      currentTool: { name: "Bash", summary: "pnpm test", since: 1_000 },
      toolCount: 1,
    });
    store().apply({ change: "updated", sessionId: "s-1", run: busy });

    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["a", "b"]);
    expect(store().runs["s-1"]?.[0]).toEqual(busy);
    expect(store().runs["s-2"]).toBeUndefined();
  });

  it("keeps live changes that arrive while the list is loading", async () => {
    let answer: (runs: AgentRun[]) => void = () => undefined;
    vi.mocked(api.listSessionAgents).mockReturnValue(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    const loading = store().load("s-1");

    const finished = agentRun({ id: "a", status: { state: "done" }, finishedAt: 9_000 });
    store().apply({ change: "finished", sessionId: "s-1", run: finished });
    store().apply({ change: "started", sessionId: "s-1", run: agentRun({ id: "c" }) });
    answer([agentRun({ id: "a" }), agentRun({ id: "b" })]);
    await loading;

    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["a", "b", "c"]);
    expect(store().runs["s-1"]?.[0]?.status).toEqual({ state: "done" });
  });
});

describe("clearing finished subagents", () => {
  const done = (id: string) => agentRun({ id, status: { state: "done" }, finishedAt: 5 });

  beforeEach(() => {
    store().apply({ change: "started", sessionId: "s-1", run: agentRun({ id: "running" }) });
    store().apply({ change: "finished", sessionId: "s-1", run: done("a") });
    store().apply({ change: "finished", sessionId: "s-1", run: done("b") });
  });

  it("clears one in the backend and drops it from the session's list", async () => {
    vi.mocked(api.dismissAgent).mockResolvedValue(undefined);

    await store().dismiss("s-1", "a");

    expect(api.dismissAgent).toHaveBeenCalledWith("s-1", "a");
    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["running", "b"]);
  });

  it("clears the finished ones the backend cleared; running ones stay", async () => {
    vi.mocked(api.dismissFinishedAgents).mockResolvedValue(["a", "b"]);

    await store().dismissFinished("s-1");

    expect(api.dismissFinishedAgents).toHaveBeenCalledWith("s-1");
    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["running"]);
  });

  it("never clears a running one, even if asked", async () => {
    await store().dismiss("s-1", "running");

    expect(api.dismissAgent).not.toHaveBeenCalled();
    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["running", "a", "b"]);
  });

  it("keeps the list when the backend refuses", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.dismissAgent).mockRejectedValue({ kind: "stillRunning", message: "running" });

    await store().dismiss("s-1", "a");

    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["running", "a", "b"]);
  });

  it("a clear heard live (another window) drops it too", () => {
    store().apply({ change: "dismissed", sessionId: "s-1", run: done("b") });

    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["running", "a"]);
  });

  it("clearing the selected one gives the selection back to its session", async () => {
    vi.mocked(api.dismissAgent).mockResolvedValue(undefined);
    store().select("s-1", "a");

    await store().dismiss("s-1", "a");

    expect(store().selected).toBeNull();
  });

  it("clearing another one keeps the selection", async () => {
    vi.mocked(api.dismissFinishedAgents).mockResolvedValue(["b"]);
    store().select("s-1", "running");

    await store().dismissFinished("s-1");

    expect(store().selected).toEqual({ sessionId: "s-1", agentId: "running" });
  });

  it("one that works again is back, and no longer counts as cleared", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([]);
    store().apply({ change: "started", sessionId: "s-1", run: done("a") });
    store().apply({ change: "dismissed", sessionId: "s-1", run: done("a") });
    store().apply({ change: "dismissed", sessionId: "s-1", run: done("b") });
    // News of how it ended leaves it cleared; a live one brings it back.
    store().apply({ change: "updated", sessionId: "s-1", run: done("a") });
    expect(store().dismissed["s-1"]).toContain("a");

    const alive = agentRun({ id: "a" });
    store().apply({ change: "updated", sessionId: "s-1", run: alive });
    expect(store().dismissed["s-1"]).toEqual(["b"]);

    vi.mocked(api.listSessionAgents).mockResolvedValue([alive, done("b")]);
    await store().load("s-1");
    expect(store().runs["s-1"]?.map((run) => run.id)).toEqual(["a", "running"]);
  });

  it("a cleared one listed again by a stale reload stays cleared", async () => {
    vi.mocked(api.dismissAgent).mockResolvedValue(undefined);
    let answer: (runs: AgentRun[]) => void = () => undefined;
    vi.mocked(api.listSessionAgents).mockReturnValue(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    const loading = store().load("s-1");

    await store().dismiss("s-1", "a");
    answer([agentRun({ id: "running" }), done("a"), done("b")]);
    await loading;

    expect(store().runs["s-1"]?.map((r) => r.id)).toEqual(["running", "b"]);
  });
});

describe("clearing stalled and silent subagents (S24)", () => {
  const silent = agentRun({ id: "q", status: { state: "silent", since: 0 } });
  const stalled = agentRun({ id: "st", status: { state: "stalled", tool: { name: "Bash", summary: "sleep 999" }, since: 0 } });
  const ids = () => store().runs["s-1"]?.map((run) => run.id);

  beforeEach(() => {
    vi.mocked(api.dismissAgent).mockResolvedValue(undefined);
    store().apply({ change: "stalled", sessionId: "s-1", run: silent });
    store().apply({ change: "stalled", sessionId: "s-1", run: stalled });
  });

  it("clears them in the backend and drops them from the session's list", async () => {
    await store().dismiss("s-1", "q");
    await store().dismiss("s-1", "st");

    expect(vi.mocked(api.dismissAgent).mock.calls).toEqual([["s-1", "q"], ["s-1", "st"]]);
    expect(ids()).toEqual([]);
  });

  it("never clears one that waits for the user", async () => {
    store().apply({ change: "waiting", sessionId: "s-1", run: { ...silent, status: { state: "waiting", since: 0 } } });

    await store().dismiss("s-1", "q");

    expect(api.dismissAgent).not.toHaveBeenCalled();
    expect(ids()).toEqual(["q", "st"]);
  });

  it("news that a cleared one is still silent, or ended, does not list it; working again does", async () => {
    await store().dismiss("s-1", "q");

    store().apply({ change: "stalled", sessionId: "s-1", run: silent });
    store().apply({ change: "finished", sessionId: "s-1", run: { ...silent, status: { state: "done" } } });
    expect(ids()).toEqual(["st"]);

    store().apply({ change: "updated", sessionId: "s-1", run: agentRun({ id: "q" }) });
    expect(ids()).toEqual(["st", "q"]);
    expect(store().dismissed["s-1"]).toEqual([]);
  });

  it("one that works again before the clear is answered stays listed", async () => {
    let answer: () => void = () => undefined;
    vi.mocked(api.dismissAgent).mockReturnValue(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    const clearing = store().dismiss("s-1", "q");

    store().apply({ change: "dismissed", sessionId: "s-1", run: silent });
    store().apply({ change: "started", sessionId: "s-1", run: agentRun({ id: "q" }) });
    answer();
    await clearing;

    expect(ids()).toEqual(["st", "q"]);
  });
});

describe("agent runs", () => {
  it("counts running, stalled and silent runs as active; stalled and silent as flagged", () => {
    const running = agentRun({ id: "r" });
    const stalled = agentRun({
      id: "st",
      status: { state: "stalled", tool: { name: "Bash", summary: "sleep 999" }, since: 0 },
    });
    const silent = agentRun({ id: "si", status: { state: "silent", since: 0 } });
    const done = agentRun({ id: "d", status: { state: "done" } });
    const failed = agentRun({ id: "f", status: { state: "failed", reason: "session ended" } });

    expect([running, stalled, silent, done, failed].map(isAgentActive)).toEqual([
      true,
      true,
      true,
      false,
      false,
    ]);
    expect([running, stalled, silent, done, failed].map(isAgentFlagged)).toEqual([
      false,
      true,
      true,
      false,
      false,
    ]);
  });

  it("names a run by its description, else its type; blank ones name nothing", () => {
    expect(agentTitle(agentRun({ id: "a", description: "Map it", agentType: "Explore" }))).toBe("Map it");
    expect(agentTitle(agentRun({ id: "b", description: " ", agentType: "Explore" }))).toBe("Explore");
    expect(agentTitle(agentRun({ id: "c", description: null, agentType: "" }))).toBeNull();
    expect(agentTypeOf(agentRun({ id: "d", agentType: "" }))).toBeNull();
  });

  it("builds the tree from parent ids, keeping start order; orphans go to the root", () => {
    const runs = [
      agentRun({ id: "a" }),
      agentRun({ id: "a1", parentId: "a" }),
      agentRun({ id: "b" }),
      agentRun({ id: "a2", parentId: "a" }),
      agentRun({ id: "a1x", parentId: "a1" }),
      agentRun({ id: "lost", parentId: "gone" }),
    ];

    const tree = buildAgentTree(runs);

    const shape = (nodes: ReturnType<typeof buildAgentTree>): unknown =>
      nodes.map((n) => (n.children.length ? { [n.run.id]: shape(n.children) } : n.run.id));
    expect(shape(tree)).toEqual([{ a: [{ a1: ["a1x"] }, "a2"] }, "b", "lost"]);
  });
});

describe("closed sessions", () => {
  it("forgets a closed session's subagents, load state, cleared ids and selection; others stay", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([agentRun({ id: "a" })]);
    vi.mocked(api.dismissAgent).mockResolvedValue(undefined);
    await store().load("s-1");
    await store().load("s-2");
    store().apply({ change: "started", sessionId: "s-1", run: agentRun({ id: "b", status: { state: "done" } }) });
    await store().dismiss("s-1", "b");
    store().select("s-1", "a");

    announceSessionClosed("s-1");

    expect(store().runs["s-1"]).toBeUndefined();
    expect(store().loadStates["s-1"]).toBeUndefined();
    expect(store().dismissed["s-1"]).toBeUndefined();
    expect(store().selected).toBeNull();
    expect(store().runs["s-2"]).toHaveLength(1);
    expect(store().loadStates["s-2"]).toBe("loaded");
  });

  it("a list still loading when its session closes leaves nothing behind", async () => {
    let answer: (runs: AgentRun[]) => void = () => undefined;
    vi.mocked(api.listSessionAgents).mockReturnValue(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    const loading = store().load("s-1");

    announceSessionClosed("s-1");
    answer([agentRun({ id: "a" })]);
    await loading;

    expect(store().runs["s-1"]).toBeUndefined();
    expect(store().loadStates["s-1"]).toBeUndefined();
  });

  it("keeps the selection of another session", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([agentRun({ id: "a" })]);
    await store().load("s-2");
    store().select("s-2", "a");

    announceSessionClosed("s-1");

    expect(store().selected).toEqual({ sessionId: "s-2", agentId: "a" });
  });
});
