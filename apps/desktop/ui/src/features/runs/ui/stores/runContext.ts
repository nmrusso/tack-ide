import { useMemo } from "react";
import { selectedRunOf, useAgentsStore, type AgentRun } from "@/features/agents";
import {
  currentWorkContext,
  useWorkContext,
  useWorktreesStore,
  worktreeContaining,
  type ProjectWorktree,
  type WorkContext,
} from "@/features/projects";
import { sessionLocationOf, useSessionLocationStore, useSessionsStore } from "@/features/sessions";
import { trimmedPath } from "@/shared/lib/paths";

/**
 * Where Run starts and what the preview shows (TECHNICAL.md §3.5 Runs: runs follow the context):
 * the worktree of the active session's selected subagent (the run is the subagent's), else the
 * worktree the context shows (pinned, or where the session works). Runs belong to a session, so
 * there is none without one.
 */
export interface RunContext {
  projectId: string;
  sessionId: string;
  /** The subagent whose worktree it is; `null`: the session's own. */
  subagent: AgentRun | null;
  /** The worktree's root folder. */
  worktree: string;
}

/** The worktree root a folder is in (as git lists them), else the folder itself. */
function worktreeRootOf(worktrees: readonly ProjectWorktree[] | undefined, path: string): string {
  const root = worktrees ? worktreeContaining(worktrees, path)?.path : undefined;
  return root === undefined ? path : trimmedPath(root);
}

export function runContextOf(
  context: WorkContext | null,
  selected: AgentRun | undefined,
  worktrees: readonly ProjectWorktree[] | undefined,
): RunContext | null {
  if (!context?.sessionId) return null;
  const worktree = worktreeRootOf(worktrees, context.cwd);
  const agentWorktree = selected?.activeWorktree ? worktreeRootOf(worktrees, selected.activeWorktree) : null;
  const subagent = selected && agentWorktree === worktree ? selected : null;
  return { projectId: context.projectId, sessionId: context.sessionId, subagent, worktree };
}

/** The run context of a session that is not the active one: where it works (as the context reads it), as its own. */
export function sessionRunContextOf(
  session: { id: string; projectId: string; cwd: string; activeWorktree?: string | null },
  location: { cwd: string } | undefined,
  worktrees: readonly ProjectWorktree[] | undefined,
): RunContext {
  return {
    projectId: session.projectId,
    sessionId: session.id,
    subagent: null,
    worktree: worktreeRootOf(worktrees, sessionLocationOf(session, location)),
  };
}

/** The run context now (shortcuts, event handlers). */
export function currentRunContext(): RunContext | null {
  const context = currentWorkContext();
  const { activeId } = useSessionsStore.getState();
  return runContextOf(
    context,
    selectedRunOf(useAgentsStore.getState(), activeId),
    context ? useWorktreesStore.getState().byProject[context.projectId] : undefined,
  );
}

/** The active run context, live. */
export function useRunContext(): RunContext | null {
  return useRunContextOf(useWorkContext());
}

/** The run context of a given work context (a page the workbench passes it to), live. */
export function useRunContextOf(context: WorkContext | null): RunContext | null {
  const activeId = context?.sessionId ?? null;
  const selected = useAgentsStore((s) => selectedRunOf(s, activeId));
  const worktrees = useWorktreesStore((s) => (context ? s.byProject[context.projectId] : undefined));
  return useMemo(() => runContextOf(context, selected, worktrees), [context, selected, worktrees]);
}

/** The run context of a session's pane: the active context for the active session, else its own. */
export function useSessionRunContext(sessionId: string): RunContext | null {
  const active = useRunContext();
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === sessionId));
  const location = useSessionLocationStore((s) => s.locations[sessionId]);
  const worktrees = useWorktreesStore((s) => (session ? s.byProject[session.projectId] : undefined));
  return useMemo(() => {
    if (active?.sessionId === sessionId) return active;
    return session ? sessionRunContextOf(session, location, worktrees) : null;
  }, [active, sessionId, session, location, worktrees]);
}
