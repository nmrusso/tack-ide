import { useMemo } from "react";
import { isAgentActive, selectedRunOf, useAgentsStore, type AgentRun } from "@/features/agents";
import {
  NO_WORKTREES,
  provideWorkContext,
  sessionContextKey,
  useProjectsStore,
  useWorkContextStore,
  useWorktreesStore,
  worktreeContaining,
  type ProjectWorktree,
  type WorkContext,
  type WorkPin,
} from "@/features/projects";
import { sessionLocationOf, useSessionLocationStore, useSessionsStore, type LocatedSession } from "@/features/sessions";
import type { LocationSourceView_Serialize } from "@/bindings";

/**
 * The work context (TECHNICAL.md §3.5 Context), computed here: the workbench is the one feature that
 * sees sessions, their subagents, the projects' worktrees and pins together. Panels get it as a prop;
 * the rest reads it through the projects port, provided at the end of this module (before anything
 * renders: the port's hook must not change between renders).
 */

interface SessionLike extends LocatedSession {
  id: string;
  projectId: string;
  name?: string | null;
}

interface ContextSources {
  sessions: { sessions: readonly SessionLike[]; activeId: string | null };
  locations: Readonly<
    Record<string, { cwd: string; branch?: string | null; source?: LocationSourceView_Serialize; since?: number | null }>
  >;
  projects: { projects: readonly { id: string; root: string }[]; activeProjectId: string | null };
  /** Each project's worktrees (absent: not listed yet). */
  worktrees?: Readonly<Record<string, readonly ProjectWorktree[]>>;
  /** Each project's pin (absent: Auto). */
  pinned?: Readonly<Record<string, WorkPin>>;
  /** The active session's selected subagent and the worktree it works in, if one is selected. */
  selectedAgent?: { id: string; worktree: string | null } | null;
}

/** Whether `path` is in a linked worktree (not the main one) of `worktrees`. */
function inLinkedWorktree(worktrees: readonly ProjectWorktree[] | undefined, path: string): boolean {
  const worktree = worktrees ? worktreeContaining(worktrees, path) : undefined;
  return worktree !== undefined && !worktree.isMain;
}

/**
 * The pin's folder, while it counts: made under this selection, Auto is not in a linked worktree,
 * and it still names one of the project's worktrees (one removed falls back to Auto).
 */
function effectivePin(
  pin: WorkPin | undefined,
  selection: { sessionId: string | null; agentId: string | null },
  locked: boolean,
  worktrees: readonly ProjectWorktree[] | undefined,
): string | null {
  if (pin === undefined || locked) return null;
  if (pin.sessionId !== selection.sessionId || pin.agentId !== selection.agentId) return null;
  if (worktrees && !worktrees.some((w) => w.path === pin.path)) return null;
  return pin.path;
}

export function activeContextOf(sources: ContextSources): WorkContext | null {
  const { sessions, locations, projects } = sources;
  const session = sessions.sessions.find((s) => s.id === sessions.activeId);
  const project = session
    ? { id: session.projectId }
    : projects.projects.find((p) => p.id === projects.activeProjectId);
  if (!project) return null;
  const worktrees = sources.worktrees?.[project.id];
  const location = session ? locations[session.id] : undefined;
  const agent = session ? (sources.selectedAgent ?? null) : null;

  const auto = session
    ? (agent?.worktree ?? sessionLocationOf(session, location))
    : (projects.projects.find((p) => p.id === project.id)?.root ?? null);
  if (auto === null) return null;
  const locked = inLinkedWorktree(worktrees, auto);
  const selection = { sessionId: session?.id ?? null, agentId: agent?.id ?? null };
  const pin = effectivePin(sources.pinned?.[project.id], selection, locked, worktrees);
  const cwd = pin ?? auto;
  const listed = worktrees?.find((w) => w.path === cwd);
  const branch = listed ? (listed.branch ?? null) : location?.cwd === cwd ? (location.branch ?? null) : null;

  return {
    sessionId: selection.sessionId,
    sessionName: session?.name ?? null,
    agentId: selection.agentId,
    projectId: project.id,
    cwd,
    branch,
    pinned: pin !== null,
    locked,
    autoCwd: auto,
    key: session ? sessionContextKey(session.id) : `project:${project.id}`,
    origin:
      agent === null && pin === null && location?.source !== undefined && location.cwd === cwd
        ? { source: location.source, since: location.since ?? null }
        : null,
  };
}

/** The selected subagent of `sessionId` as the context needs it. */
function selectedAgentOf(state: Parameters<typeof selectedRunOf>[0], sessionId: string | null) {
  const run = selectedRunOf(state, sessionId);
  return run ? { id: run.id, worktree: run.activeWorktree ?? null } : null;
}

/** The active context now (event handlers, shortcuts). */
export function activeContext(): WorkContext | null {
  const { activeId } = useSessionsStore.getState();
  return activeContextOf({
    sessions: useSessionsStore.getState(),
    locations: useSessionLocationStore.getState().locations,
    projects: useProjectsStore.getState(),
    worktrees: useWorktreesStore.getState().byProject,
    pinned: useWorkContextStore.getState().pinned,
    selectedAgent: selectedAgentOf(useAgentsStore.getState(), activeId),
  });
}

/** The active session's fields the context reads, each a primitive (a status tick changes none). */
function useActiveSessionFields() {
  const active = (s: { sessions: readonly SessionLike[]; activeId: string | null }) =>
    s.sessions.find((x) => x.id === s.activeId);
  const id = useSessionsStore((s) => active(s)?.id ?? null);
  const projectId = useSessionsStore((s) => active(s)?.projectId ?? null);
  const name = useSessionsStore((s) => active(s)?.name ?? null);
  const cwd = useSessionsStore((s) => active(s)?.cwd ?? null);
  const activeWorktree = useSessionsStore((s) => active(s)?.activeWorktree ?? null);
  return useMemo(
    () => (id === null || projectId === null || cwd === null ? undefined : { id, projectId, name, cwd, activeWorktree }),
    [id, projectId, name, cwd, activeWorktree],
  );
}

/**
 * The active context, re-rendering when any part of it changes — and only then: every selector reads
 * a primitive or a record that changes with the context, so a session's status tick re-renders nothing.
 */
export function useActiveContext(): WorkContext | null {
  const activeId = useSessionsStore((s) => s.activeId);
  const session = useActiveSessionFields();
  const location = useSessionLocationStore((s) => (activeId ? s.locations[activeId] : undefined));
  const projects = useProjectsStore((s) => s.projects);
  const activeProjectId = useProjectsStore((s) => s.activeProjectId);
  const worktrees = useWorktreesStore((s) => s.byProject);
  const pinned = useWorkContextStore((s) => s.pinned);
  const agentId = useAgentsStore((s) => selectedRunOf(s, activeId)?.id ?? null);
  const agentWorktree = useAgentsStore((s) => selectedRunOf(s, activeId)?.activeWorktree ?? null);
  return useMemo(
    () =>
      activeContextOf({
        sessions: { sessions: session ? [session] : [], activeId },
        locations: activeId && location ? { [activeId]: location } : {},
        projects: { projects, activeProjectId },
        worktrees,
        pinned,
        selectedAgent: agentId === null ? null : { id: agentId, worktree: agentWorktree },
      }),
    [activeId, session, location, projects, activeProjectId, worktrees, pinned, agentId, agentWorktree],
  );
}

/** The folder the files UI (tree, finder, editor) works in; `null` with no project open. */
export function useActiveRoot(): string | null {
  return useActiveContext()?.cwd ?? null;
}

/**
 * The worktrees of a project where work happens now: where each of its sessions works (its own
 * folder) and where each of their running subagents works.
 */
export function activeWorktreePaths(
  worktrees: readonly ProjectWorktree[],
  sessions: readonly SessionLike[],
  locations: Readonly<Record<string, { cwd: string }>>,
  runs: Readonly<Record<string, readonly AgentRun[]>>,
): ReadonlySet<string> {
  const active = new Set<string>();
  const mark = (path: string | null | undefined) => {
    const worktree = path ? worktreeContaining(worktrees, path) : undefined;
    if (worktree) active.add(worktree.path);
  };
  for (const session of sessions) {
    mark(sessionLocationOf(session, locations[session.id]));
    for (const run of runs[session.id] ?? []) {
      if (isAgentActive(run)) mark(run.activeWorktree);
    }
  }
  return active;
}

/** {@link activeWorktreePaths} of a project, live. */
export function useActiveWorktrees(projectId: string | null): ReadonlySet<string> {
  const worktrees = useWorktreesStore((s) => (projectId ? s.byProject[projectId] : undefined) ?? NO_WORKTREES);
  const sessions = useSessionsStore((s) => s.sessions);
  const locations = useSessionLocationStore((s) => s.locations);
  const runs = useAgentsStore((s) => s.runs);
  return useMemo(
    () =>
      activeWorktreePaths(
        worktrees,
        sessions.filter((s) => s.projectId === projectId),
        locations,
        runs,
      ),
    [worktrees, sessions, locations, runs, projectId],
  );
}

provideWorkContext({ current: activeContext, use: useActiveContext });
