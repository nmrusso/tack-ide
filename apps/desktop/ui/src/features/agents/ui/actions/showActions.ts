import { useAgentsStore } from "@/features/agents/ui/stores/agentsStore";
import { useRightPanelStore } from "@/features/layout";
import { useWorkContextStore } from "@/features/projects";
import { activateSession } from "@/features/sessions";

/**
 * A click on a session's sidebar row (or its palette entry, an inbox request, a plan, a run): it
 * shows in the focused pane with its terminal focused, its subagent selection is cleared and so is a
 * worktree picked to look at: the context goes back to where the session works.
 */
export function showSession(sessionId: string): void {
  const agents = useAgentsStore.getState();
  if (agents.selected?.sessionId === sessionId) agents.select(sessionId, null);
  useWorkContextStore.getState().clear();
  activateSession(sessionId);
}

/**
 * A click on a subagent's sidebar row: its session becomes the active one and the subagent the
 * selected one, so the context moves to its worktree (a picked worktree is dropped) and the right
 * panel opens the Subagents tab on its live view.
 */
export function showSubagent(sessionId: string, agentId: string): void {
  // Activate first: switching sessions drops another session's selection.
  activateSession(sessionId);
  useAgentsStore.getState().select(sessionId, agentId);
  useWorkContextStore.getState().clear();
  useRightPanelStore.getState().show("subagents");
}
