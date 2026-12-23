/**
 * Public API of the agents module, for other modules.
 *
 * - `AgentRun`: a session's subagent run (the backend's view).
 * - `useAgentsStore`, `useSessionAgents(sessionId)`, `NO_RUNS`: every session's runs and the selected one.
 * - `isAgentActive(run)`, `isAgentFlagged(run)`: whether a run still works, and whether it needs a look;
 *   `activeRuns(runs)`: the ones still going, nested, a waiting one first.
 * - `agentLabel(t, run)`, `agentStatusText(t, language, run, now)`, `AgentStatusMark`: how a run is
 *   named, described and marked.
 * - `SessionActivityBadge`: a session's dot or badge, with what its subagents do (use it wherever a session is
 *   drawn); `subagentsActivity(runs)`, `useSubagentsActivity(sessionId)`: that part alone.
 * - `ClearSubagentButton`: takes an ended, stalled or silent run out of the lists.
 * - `SubagentCounter`, `AgentWorktree`: a session's active subagents, and the worktree a run works in.
 * - `SubagentsPanel`: the right panel's Subagents tab, for the work context it is given (`RequestNotice`: what
 *   shows the request a waiting one has, handed in by the workbench).
 * - `showSession(id)` / `showSubagent(sessionId, agentId)`: what a click on a session or a subagent
 *   does (the session shows with its terminal focused; the selection and a picked worktree follow).
 * - `useAgents()`: the app root's wiring of subagents (mount once).
 */
export type { AgentRun } from "./domain/types";
export { AgentWorktree } from "./ui/components/AgentWorktree";
export { ClearSubagentButton } from "./ui/components/ClearSubagentButton";
export { AgentStatusMark } from "./ui/components/AgentStatusMark";
export { SessionActivityBadge } from "./ui/components/SessionActivityBadge";
export { agentLabel, agentStatusText } from "./domain/describeAgentRun";
export { showSession, showSubagent } from "./ui/actions/showActions";
export { SubagentCounter } from "./ui/components/SubagentCounter";
export { SubagentsPanel } from "./ui/components/SubagentsPanel";
export { activeRuns, isAgentActive, isAgentFlagged, subagentsActivity } from "./domain/agentRuns";
export { NO_RUNS, selectedRunOf, useAgentsStore, useSessionAgents, useSubagentsActivity } from "./ui/stores/agentsStore";
export { useAgents } from "./ui/hooks/useAgents";
