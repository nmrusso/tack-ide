import type { SessionLocation } from "./types";

/** Whether `next` says something new about a session's location (where, on which branch, why, since when). */
export function locationChanged(known: SessionLocation | undefined, next: SessionLocation): boolean {
  return (
    known?.cwd !== next.cwd ||
    known.branch !== next.branch ||
    known.since !== next.since ||
    JSON.stringify(known.source) !== JSON.stringify(next.source)
  );
}

/** A turn ended (or the CLI started): the agent may have moved, or switched branches. */
export function isSettled(state: string): boolean {
  return state === "running" || state === "idle" || state === "waiting";
}

/** The fields of a session {@link sessionLocationOf} and {@link sessionWorktreeOf} read. */
export interface LocatedSession {
  cwd: string;
  activeWorktree?: string | null;
  workWorktree?: string | null;
}

/**
 * Where a session works (TECHNICAL.md §3.5 Project, "The session owns the worktree"): the folder its
 * main agent last reported, else the worktree it last moved to, else where it was launched. Never
 * where its subagents work.
 */
export function sessionLocationOf(session: LocatedSession, location: { cwd: string } | undefined): string {
  return location?.cwd ?? session.activeWorktree ?? session.cwd;
}

/**
 * The worktree a session works in, whose pull request is its own (TECHNICAL.md §3.5 Session, "Location"): the
 * linked worktree its main agent last moved into, kept while its hooks report the main checkout again or after
 * a restart, else where it works ({@link sessionLocationOf}). Only for pull requests: where it is stays its
 * location.
 */
export function sessionWorktreeOf(session: LocatedSession, location: { cwd: string } | undefined): string {
  return session.workWorktree ?? sessionLocationOf(session, location);
}
