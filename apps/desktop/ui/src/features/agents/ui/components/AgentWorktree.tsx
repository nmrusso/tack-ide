import type { AgentRun } from "@/features/agents/domain/types";
import { WorktreeLabel } from "@/features/projects";
import { useSessionsStore } from "@/features/sessions";

/**
 * Where a subagent works (the worktree its latest tool call landed in), as a small branch label;
 * nothing until some call was attributed, or while it works in the main worktree. Selecting the
 * subagent is what moves the panels there (the context selector is the only manual override).
 */
export function AgentWorktree({ run, className }: { run: AgentRun; className?: string }) {
  const projectId = useSessionsStore((s) => s.sessions.find((x) => x.id === run.sessionId)?.projectId);
  return (
    <WorktreeLabel
      projectId={projectId}
      path={run.activeWorktree ?? null}
      labelKey="projects.worktrees.agent.worksIn"
      {...(className ? { className } : {})}
    />
  );
}
