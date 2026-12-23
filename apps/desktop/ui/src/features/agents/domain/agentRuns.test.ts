import { describe, expect, it } from "vitest";
import { agentRun } from "./agentRuns.fixtures";
import { activeRuns, buildAgentTree, isAgentClearable, subagentsActivity, type AgentNode } from "./agentRuns";
import type { AgentRun } from "./types";

const WAITING: AgentRun["status"] = { state: "waiting", since: 0 };
const DONE: AgentRun["status"] = { state: "done" };
const STALLED: AgentRun["status"] = { state: "stalled", tool: { name: "Bash", summary: "x" }, since: 0 };

const ids = (nodes: readonly AgentNode[]): unknown[] =>
  nodes.map((node) => (node.children.length === 0 ? node.run.id : [node.run.id, ids(node.children)]));

describe("what a session's subagents do", () => {
  it.each<[string, AgentRun["status"][], string]>([
    ["no subagent", [], "none"],
    ["only finished ones", [DONE, { state: "failed", reason: "x" }], "none"],
    ["one at work", [DONE, { state: "running" }], "working"],
    ["a stalled one, still going", [STALLED], "working"],
    ["one waiting among working ones", [{ state: "running" }, WAITING, STALLED], "waiting"],
  ])("%s", (_, statuses, expected) => {
    expect(subagentsActivity(statuses.map((status, i) => agentRun({ id: `a${String(i)}`, status })))).toBe(expected);
  });
});

describe("which subagents the user can clear from the lists (S24)", () => {
  it.each<[AgentRun["status"], boolean]>([
    [{ state: "running" }, false],
    [WAITING, false],
    [STALLED, true],
    [{ state: "silent", since: 0 }, true],
    [DONE, true],
    [{ state: "failed", reason: "x" }, true],
  ])("%o: %s", (status, expected) => {
    expect(isAgentClearable(agentRun({ id: "a", status }))).toBe(expected);
  });
});

describe("the subagents that wait for the user come first", () => {
  const runs = [
    agentRun({ id: "a" }),
    agentRun({ id: "b" }),
    agentRun({ id: "b1", parentId: "b" }),
    agentRun({ id: "b2", parentId: "b", status: WAITING }),
    agentRun({ id: "c", status: WAITING }),
    agentRun({ id: "d", status: DONE }),
  ];

  it("in the tree, with the branch that holds one; the others keep their order", () => {
    expect(ids(buildAgentTree(runs))).toEqual([["b", ["b2", "b1"]], "c", "a", "d"]);
  });

  it("in the list of active ones, each under the one that launched it", () => {
    expect(activeRuns(runs).map(({ run, depth }) => [run.id, depth])).toEqual([
      ["b", 0],
      ["b2", 1],
      ["b1", 1],
      ["c", 0],
      ["a", 0],
    ]);
  });

  it("a finished one leaves the list, not its children", () => {
    const orphaned = [agentRun({ id: "p", status: DONE }), agentRun({ id: "kid", parentId: "p" })];
    expect(activeRuns(orphaned).map(({ run, depth }) => [run.id, depth])).toEqual([["kid", 1]]);
  });
});
