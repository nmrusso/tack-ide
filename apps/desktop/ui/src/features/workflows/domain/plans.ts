import type { PlanView_Serialize, SessionStatusView } from "@/bindings";
import { isInside } from "@/shared/lib/paths";

/* The plans index's rule for who works on a plan (TECHNICAL.md §5, Plans index). */

/** A session as the plans index needs it: who it is, whether its CLI runs, and where it works now. */
export interface PlanSessionCandidate {
  id: string;
  name: string | null;
  status: SessionStatusView;
  /** Where its main agent works now (absolute folder). */
  location: string;
}

/** Whether a session's CLI still runs (it can be working on something). */
function isLive(status: SessionStatusView): boolean {
  return status.state !== "exited" && status.state !== "failed" && status.state !== "interrupted";
}

/** The deepest of `worktrees` that contains `path` (a linked worktree may sit inside the main one). */
function worktreeOf(worktrees: readonly string[], path: string): string | undefined {
  let found: string | undefined;
  for (const worktree of worktrees) {
    if (isInside(worktree, path) && (found === undefined || worktree.length > found.length)) found = worktree;
  }
  return found;
}

/**
 * The live session working on `plan` (TECHNICAL.md §5, Plans index): one whose agent works in the
 * plan's worktree, when that worktree's branch owns the plan (a copy inherited from another branch
 * has nobody working on it there). The active session wins; else the first in `sessions`' order.
 * `worktrees` are the known working trees, so a session in a linked worktree is not counted for
 * the main checkout that contains its folder. `null` when none is.
 */
export function sessionWorkingOn(
  plan: PlanView_Serialize,
  sessions: readonly PlanSessionCandidate[],
  worktrees: readonly string[],
  activeId: string | null,
): PlanSessionCandidate | null {
  if (!plan.owned) return null;
  const known = worktrees.includes(plan.worktreePath) ? worktrees : [...worktrees, plan.worktreePath];
  const working = sessions.filter(
    (session) => isLive(session.status) && worktreeOf(known, session.location) === plan.worktreePath,
  );
  return working.find((session) => session.id === activeId) ?? working[0] ?? null;
}
