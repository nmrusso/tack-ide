import type { AgentRun } from "@/features/agents";
import type { SessionView } from "@/features/sessions";
import { isInside } from "@/shared/lib/paths";
import type { ReviewScope } from "./types";

/**
 * Whose work a review of a worktree is about (TECHNICAL.md §3.5 Reviews): the active session's,
 * or the subagent selected under it when that subagent works in this worktree (the message goes to
 * the session, which passes it on).
 */
export interface ReviewContext {
  scope: ReviewScope;
  session: SessionView;
  subagent: AgentRun | null;
}

export function reviewContextOf(
  session: SessionView | undefined,
  selected: AgentRun | undefined,
  worktreePath: string | null,
): ReviewContext | null {
  if (!session || worktreePath === null) return null;
  const worktree = selected?.activeWorktree;
  const subagent = selected && worktree && isInside(worktreePath, worktree) ? selected : null;
  return { scope: { sessionId: session.id, worktreePath }, session, subagent };
}
