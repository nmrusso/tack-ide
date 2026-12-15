import { useProjectsStore, useWorkContextStore } from "@/features/projects";
import { sidebarOrder } from "../../domain/sidebarOrder";
import type { SessionView } from "../../domain/types";
import { useSessionsStore } from "../stores/sessionsStore";

const sessions = () => useSessionsStore.getState();

/** The project's open sessions, in the order the sidebar lists them. */
export function sessionsOfProject(projectId: string): SessionView[] {
  return sidebarOrder(sessions().sessions, useProjectsStore.getState().projects).filter((s) => s.projectId === projectId);
}

/** The project's first session in the sidebar, or `null` when it has none open. */
export function firstSessionOf(projectId: string): SessionView | null {
  return sessionsOfProject(projectId)[0] ?? null;
}

/**
 * Shows a session with its terminal focused (the pane grid follows: in its pane, else the focused
 * one) and makes its project the active one. Selecting another session drops the worktree picked to
 * look at (TECHNICAL.md §3.5 Context). A session it does not know changes nothing.
 */
export function activateSession(sessionId: string): void {
  const session = sessions().sessions.find((s) => s.id === sessionId);
  if (!session) return;
  if (sessions().activeId !== sessionId) useWorkContextStore.getState().clear();
  sessions().activate(sessionId);
  useProjectsStore.getState().setActive(session.projectId);
}

/** Activates the session at `index` (0-based) in sidebar order, if there is one (`Alt+N`). */
export function activateSessionAt(index: number): void {
  const session = sidebarOrder(sessions().sessions, useProjectsStore.getState().projects)[index];
  if (session) activateSession(session.id);
}

/** Activates the session `step` places away in sidebar order, wrapping around (`Ctrl+Tab`). */
export function activateNextSession(step: 1 | -1): void {
  const { sessions: open, activeId } = sessions();
  if (open.length === 0) return;
  const ordered = sidebarOrder(open, useProjectsStore.getState().projects);
  const current = ordered.findIndex((s) => s.id === activeId);
  activateSessionAt(current < 0 ? 0 : (current + step + ordered.length) % ordered.length);
}

/** Gives the keyboard back to the active session's terminal (`Esc` from the file tree or the editor). */
export function focusActiveSession(): void {
  const { activeId } = sessions();
  if (activeId) activateSession(activeId);
}

/**
 * Shows a project (the palette's projects): its first session in the sidebar takes the keyboard; a
 * project without sessions just becomes the shown one (its grid has no session to focus).
 */
export function showProject(projectId: string): void {
  const first = firstSessionOf(projectId);
  if (first) activateSession(first.id);
  else useProjectsStore.getState().setActive(projectId);
}
