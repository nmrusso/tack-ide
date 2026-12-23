import type { SubagentsActivity } from "@/features/session-status";
import type { AgentRun } from "./types";

/** Still running: on a tool, between tools, waiting for the user, stalled or silent (not done nor failed). */
export function isAgentActive(run: AgentRun): boolean {
  const { state } = run.status;
  return state === "running" || state === "waiting" || state === "stalled" || state === "silent";
}

/** A request of it waits for the user's answer. */
export function isAgentWaiting(run: AgentRun): boolean {
  return run.status.state === "waiting";
}

/** What a session's subagents do, taken together (how its own row, tab and status show them). */
export function subagentsActivity(runs: readonly AgentRun[]): SubagentsActivity {
  if (runs.some(isAgentWaiting)) return "waiting";
  return runs.some(isAgentActive) ? "working" : "none";
}

/** Flagged by stall detection: stalled on a tool or silent (R17). */
export function isAgentFlagged(run: AgentRun): boolean {
  const { state } = run.status;
  return state === "stalled" || state === "silent";
}

/** The user can clear it from the lists: it ended, stalled or went silent; one at work, or waiting for the user, stays. */
export function isAgentClearable(run: AgentRun): boolean {
  return !isAgentActive(run) || isAgentFlagged(run);
}

/** A name as the backend sends it; a blank one names nothing. */
function named(text: string | null): string | null {
  return text !== null && text.trim() !== "" ? text : null;
}

/** Its type (`general-purpose`, `Explore`…), when known. */
export function agentTypeOf(run: AgentRun): string | null {
  return named(run.agentType);
}

/** What a run is called when known: its description, else its type; `null` when neither is. */
export function agentTitle(run: AgentRun): string | null {
  return named(run.description) ?? agentTypeOf(run);
}

export interface AgentNode {
  run: AgentRun;
  children: AgentNode[];
}

/**
 * The session → subagents tree: each run under the run that launched it; the ones that wait for the
 * user, or hold one that does, first, then in start order. A run whose parent is the main agent, or
 * unknown, is a root.
 */
export function buildAgentTree(runs: readonly AgentRun[]): AgentNode[] {
  const nodes = new Map(runs.map((run) => [run.id, { run, children: [] as AgentNode[] }]));
  const roots: AgentNode[] = [];
  for (const node of nodes.values()) {
    const parent = node.run.parentId === null ? undefined : nodes.get(node.run.parentId);
    if (parent && parent !== node) parent.children.push(node);
    else roots.push(node);
  }
  return waitingFirst(roots);
}

const holdsWaiting = (node: AgentNode): boolean => isAgentWaiting(node.run) || node.children.some(holdsWaiting);

function waitingFirst(nodes: readonly AgentNode[]): AgentNode[] {
  const ordered = nodes.map((node) => ({ run: node.run, children: waitingFirst(node.children) }));
  return [...ordered.filter(holdsWaiting), ...ordered.filter((node) => !holdsWaiting(node))];
}

/** A run in a list, and how deep it is nested under the session's main agent (0: launched by it). */
export interface NestedRun {
  run: AgentRun;
  depth: number;
}

/** The runs still going, each after the one that launched it, in the tree's order (a waiting one first). */
export function activeRuns(runs: readonly AgentRun[]): NestedRun[] {
  const flat = (nodes: readonly AgentNode[], depth: number): NestedRun[] =>
    nodes.flatMap(({ run, children }) => [{ run, depth }, ...flat(children, depth + 1)]);
  return flat(buildAgentTree(runs), 0).filter(({ run }) => isAgentActive(run));
}
