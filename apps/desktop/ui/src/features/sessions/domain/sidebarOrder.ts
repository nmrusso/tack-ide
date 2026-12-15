import type { SessionView } from "./types";

/** A project as the sidebar orders by it: the open projects, in opening order. */
export type ProjectOrder = readonly { readonly id: string }[];

/** Tab order: what the open sessions are kept sorted by. */
export function byTabOrder(a: SessionView, b: SessionView): number {
  return a.tabOrder - b.tabOrder;
}

/**
 * The sessions as the sidebar lists them: grouped by project, projects in the order given (the open
 * projects, in opening order; sessions of a project not listed go last), each group in tab order.
 * Pure: a component gets it from `useSidebarOrder()`, which follows both stores.
 */
export function sidebarOrder(sessions: readonly SessionView[], projects: ProjectOrder): SessionView[] {
  const rank = (projectId: string) => {
    const index = projects.findIndex((p) => p.id === projectId);
    return index < 0 ? projects.length : index;
  };
  return [...sessions].sort((a, b) => rank(a.projectId) - rank(b.projectId) || byTabOrder(a, b));
}

/**
 * The session that takes over when `closing` goes: the next one of its project, or the previous one
 * if it was the last; with none left there, the next one in the sidebar.
 */
export function successorOf(sessions: readonly SessionView[], closing: string, projects: ProjectOrder): string | null {
  const ordered = sidebarOrder(sessions, projects);
  const index = ordered.findIndex((s) => s.id === closing);
  const gone = ordered[index];
  if (!gone) return null;
  const sameProject = (s: SessionView | undefined) => s?.projectId === gone.projectId ? s : undefined;
  return (
    sameProject(ordered[index + 1]) ??
    sameProject(ordered[index - 1]) ??
    ordered[index + 1] ??
    ordered[index - 1]
  )?.id ?? null;
}
