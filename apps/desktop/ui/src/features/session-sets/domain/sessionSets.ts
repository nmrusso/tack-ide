import type { SessionSetEntry, SessionSetView } from "./types";

/** Orders sets most recently saved first (for `Array.prototype.sort`). */
export function newestFirst(a: SessionSetView, b: SessionSetView): number {
  return b.updatedAt - a.updatedAt;
}

/** The project's sets: several sessions put away together under a name. */
export function groupSetsOf(sets: readonly SessionSetView[]): SessionSetView[] {
  return sets.filter((set) => set.kind === "group");
}

/** The sessions saved for later, one by one. */
export function savedSessionsOf(sets: readonly SessionSetView[]): SessionSetView[] {
  return sets.filter((set) => set.kind === "single");
}

/** The session a set of kind `single` holds. */
export function savedSessionOf(set: SessionSetView): SessionSetEntry | undefined {
  return set.kind === "single" ? set.entries[0] : undefined;
}

/** What tells whether an open session is the saved one. */
interface OpenSession {
  id: string;
  provider: SessionSetEntry["provider"];
  providerSessionId?: string | null;
}

/**
 * The open session that is the saved one: it runs the same conversation or, saved without one, it is
 * the very same session. Opening it again would run one conversation twice.
 */
export function openSessionOf<S extends OpenSession>(entry: SessionSetEntry, open: readonly S[]): S | undefined {
  if (!entry.conversationId) return open.find((session) => session.id === entry.sessionId);
  return open.find((s) => s.provider === entry.provider && s.providerSessionId === entry.conversationId);
}

/** Whether one of the set's sessions is open now: the set is then its project's active one. */
export function isSetActive(set: SessionSetView, openSessionIds: ReadonlySet<string>): boolean {
  return set.entries.some((entry) => entry.sessionId != null && openSessionIds.has(entry.sessionId));
}

/**
 * The project's active set: the most recently saved of those holding an open session (one restored,
 * or saved and kept open), or `null`. A session saved for later is nobody's active set.
 */
export function activeSetOf(sets: readonly SessionSetView[], openSessionIds: ReadonlySet<string>): SessionSetView | null {
  return sets.find((s) => s.kind === "group" && isSetActive(s, openSessionIds)) ?? null;
}
