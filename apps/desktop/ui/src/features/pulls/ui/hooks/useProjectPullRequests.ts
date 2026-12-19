import { useEffect, useMemo } from "react";
import { isAgentActive, NO_RUNS, useAgentsStore } from "@/features/agents";
import { useProjectWorktrees } from "@/features/projects";
import { projectPullRequests, type ProjectPullRequests, type PullRequestWorker } from "@/features/pulls/domain/projectPullRequests";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import { sessionWorktreeOf, useSessionLocationStore, useSidebarOrder } from "@/features/sessions";
import { worktreeRoot } from "./worktreeRoot";
import { trimmedPath } from "@/shared/lib/paths";

/** A list of paths as one string (a path holds no NUL), so an effect runs only when it changes. */
const SEPARATOR = "\u0000";
const pathsOf = (joined: string) => (joined === "" ? [] : joined.split(SEPARATOR));

/**
 * Everyone who works on something in a project: each of its sessions, in the worktree it works in (kept while
 * its main agent is back in the main checkout), and each of their listed subagents, ended ones included, in
 * the worktree it works in.
 */
function useProjectWorkers(projectId: string | null): readonly PullRequestWorker[] {
  const sessions = useSidebarOrder();
  const locations = useSessionLocationStore((s) => s.locations);
  const runs = useAgentsStore((s) => s.runs);
  const worktrees = useProjectWorktrees(projectId);
  const byBranch = usePullsStore((s) => s.byBranch);
  const byPath = usePullsStore((s) => s.byPath);

  return useMemo(
    () =>
      sessions
        .filter((session) => session.projectId === projectId)
        .flatMap((session) => {
          const folder = sessionWorktreeOf(session, locations[session.id]);
          const main: PullRequestWorker = {
            sessionId: session.id,
            agentId: null,
            isActive: true,
            path: worktreeRoot({ byBranch, byPath }, worktrees, folder),
          };
          const subagents = (runs[session.id] ?? NO_RUNS).flatMap((run): PullRequestWorker[] =>
            run.activeWorktree
              ? [{ sessionId: session.id, agentId: run.id, isActive: isAgentActive(run), path: trimmedPath(run.activeWorktree) }]
              : [],
          );
          return [main, ...subagents];
        }),
    [sessions, projectId, locations, runs, worktrees, byBranch, byPath],
  );
}

/**
 * The pull requests of a project's sessions and subagents, asked about once per worktree and then kept
 * current by `pull-request-changed` while some view shows them.
 */
export function useProjectPullRequests(projectId: string | null): ProjectPullRequests {
  const workers = useProjectWorkers(projectId);
  const byBranch = usePullsStore((s) => s.byBranch);
  const byPath = usePullsStore((s) => s.byPath);
  const sessionIds = [...new Set(workers.map((worker) => worker.sessionId))].join(SEPARATOR);
  const paths = [...new Set(workers.map((worker) => worker.path))].sort();
  const followed = paths.join(SEPARATOR);
  const missing = paths.filter((path) => byPath[path] === undefined).join(SEPARATOR);

  useEffect(() => {
    for (const sessionId of pathsOf(sessionIds)) useAgentsStore.getState().ensureLoaded(sessionId);
  }, [sessionIds]);
  useEffect(() => {
    const stops = pathsOf(followed).map((path) => usePullsStore.getState().follow(path));
    return () => {
      for (const stop of stops) stop();
    };
  }, [followed]);
  useEffect(() => {
    for (const path of pathsOf(missing)) usePullsStore.getState().ensure(path);
  }, [missing]);

  return useMemo(() => projectPullRequests(workers, { byBranch, byPath }), [workers, byBranch, byPath]);
}
