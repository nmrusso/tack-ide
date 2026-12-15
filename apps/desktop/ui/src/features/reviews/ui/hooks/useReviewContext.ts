import { useMemo } from "react";
import { selectedRunOf, useAgentsStore } from "@/features/agents";
import { useDiffWindowReview } from "@/features/changes";
import { reviewContextOf, type ReviewContext } from "@/features/reviews/domain/reviewContext";
import { useSessionsStore } from "@/features/sessions";

/**
 * The review context of a worktree (its root, as Changes reports it), live; `null` with no active
 * session. In the popped-out diff's window (no sessions of its own) the main window's active session
 * and selected subagent count instead (`useDiffWindowReview`).
 */
export function useReviewContext(worktreePath: string | null): ReviewContext | null {
  const override = useDiffWindowReview();
  const activeSession = useSessionsStore((s) => s.sessions.find((x) => x.id === s.activeId));
  const activeSelected = useAgentsStore((s) => selectedRunOf(s, activeSession?.id ?? null));
  const session = override === undefined ? activeSession : (override?.session ?? undefined);
  const selected = override === undefined ? activeSelected : (override?.subagent ?? undefined);
  return useMemo(() => reviewContextOf(session, selected, worktreePath), [session, selected, worktreePath]);
}
