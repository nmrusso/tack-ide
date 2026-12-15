import type { LocationSourceView_Serialize } from "@/bindings";

/**
 * The context every panel follows (TECHNICAL.md §3.5 Context, §5 per-session context): the folder
 * Files, Changes, Artifacts, Skills and the status bar show. Auto is where the selection works: the
 * selected subagent's worktree (sidebar, palette or the Subagents tab), else the active session's own
 * folder (where its main agent works; a subagent's work never moves it); the project's root while no
 * session is active. Only a click moves it: selecting a session or a subagent. While Auto is in the
 * main checkout the user may pin another worktree to look at; while it is in a linked worktree the
 * context is that worktree (the selector is a label).
 *
 * The workbench computes it and passes it down: panels take it as a prop, the rest reads it through
 * `useWorkContext()` / `currentWorkContext()`.
 */
export interface WorkContext {
  /** The active session; `null` when none is (the project's root is used then). */
  sessionId: string | null;
  sessionName: string | null;
  /** The selected subagent of the active session; `null` when none is. */
  agentId: string | null;
  projectId: string;
  /** Where the panels look. */
  cwd: string;
  /** The branch checked out in `cwd`, when known; `null` = whatever is checked out there. */
  branch: string | null;
  /** The user pinned `cwd` (else Auto). */
  pinned: boolean;
  /** Auto is in a linked worktree of the project: the context is that worktree, no pin applies. */
  locked: boolean;
  /** Where Auto points (where the selection works): `cwd` itself unless pinned. */
  autoCwd: string | null;
  /** What per-session UI state (expanded folders…) is remembered under. */
  key: string;
  /**
   * Why the context is where it is, while it is the session's own location (no subagent selected, no
   * pin) and the backend said: what placed the session there and since when. `null` otherwise.
   */
  origin: LocationOrigin | null;
}

/** What placed a session where it works, and since when (ms; `null` when unknown). */
export interface LocationOrigin {
  source: LocationSourceView_Serialize;
  since: number | null;
}

/** The key a session's own UI state is remembered under. */
export function sessionContextKey(sessionId: string): string {
  return `session:${sessionId}`;
}
