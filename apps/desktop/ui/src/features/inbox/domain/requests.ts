import { filterRecord, omitKey } from "@/shared/lib/records";
import type { PendingRequest } from "./types";

/** How long what just moved or came up takes no answer: enough to see it before a press aimed at what was there. */
export const PAUSE_MS = 500;

/** One request, across sessions: `"<sessionId>\n<requestId>"`. */
export type RequestKey = string;

export function requestKey(sessionId: string, requestId: string): RequestKey {
  return `${sessionId}\n${requestId}`;
}

export function keyOf(request: Pick<PendingRequest, "sessionId" | "id">): RequestKey {
  return requestKey(request.sessionId, request.id);
}

/** What the user picked and typed for one question of a question request, before sending. */
export interface QuestionDraft {
  /** The options picked (one, unless the question is multi-select). */
  picked: readonly string[];
  /** The user's own words. */
  own: string;
}

/** Where the inbox opens: a request, or a session's first request. */
export type InboxTarget = { sessionId: string; requestId: string } | { sessionId: string };

/** Pending requests by session, oldest first; a session with none has no entry. */
export type RequestsBySession = Readonly<Record<string, readonly PendingRequest[]>>;

/** Never a fresh `[]` from a selector (zustand compares by reference). */
export const NO_REQUESTS: readonly PendingRequest[] = [];

export interface InboxGroup {
  sessionId: string;
  requests: readonly PendingRequest[];
}

const receivedAt = (request: PendingRequest) => request.receivedAt ?? 0;

/** The sessions with pending requests, the one waiting longest first; each with its requests, oldest first. */
export function inboxGroups(bySession: RequestsBySession): InboxGroup[] {
  return Object.entries(bySession)
    .filter(([, requests]) => requests.length > 0)
    .map(([sessionId, requests]) => ({ sessionId, requests }))
    .sort(
      (a, b) =>
        Math.min(...a.requests.map(receivedAt)) - Math.min(...b.requests.map(receivedAt)) ||
        a.sessionId.localeCompare(b.sessionId),
    );
}

/** Every pending request in the order the inbox shows them. */
export function inboxItems(bySession: RequestsBySession): PendingRequest[] {
  return inboxGroups(bySession).flatMap((group) => group.requests);
}

/**
 * The requests of a session's subagents the app can answer, oldest first. One that only the terminal
 * takes any more is not among them: Claude shows its prompt there.
 */
export function subagentRequests(requests: readonly PendingRequest[]): PendingRequest[] {
  return requests.filter((request) => request.agentId !== null && request.kind !== "openSession");
}

/** How many requests wait, in every session. */
export function pendingCount(bySession: RequestsBySession): number {
  return Object.values(bySession).reduce((total, requests) => total + requests.length, 0);
}

/** `bySession` with a session's list replaced (an empty one drops the session). */
export function withSession(
  bySession: RequestsBySession,
  sessionId: string,
  requests: readonly PendingRequest[],
): RequestsBySession {
  return requests.length === 0 ? omitKey(bySession, sessionId) : { ...bySession, [sessionId]: requests };
}

/**
 * The current request once the list changed: the same one while it waits; when it left, the one
 * now at its place (the one after it), else the last one.
 */
export function followCurrent(
  current: RequestKey | null,
  before: RequestsBySession,
  after: RequestsBySession,
): RequestKey | null {
  const now = inboxItems(after).map(keyOf);
  if (current !== null && now.includes(current)) return current;
  if (now.length === 0) return null;
  const was = current === null ? -1 : inboxItems(before).map(keyOf).indexOf(current);
  if (was < 0) return now[0] ?? null;
  const survivors = inboxItems(before)
    .map(keyOf)
    .slice(was + 1)
    .find((key) => now.includes(key));
  return survivors ?? now[now.length - 1] ?? null;
}

/**
 * How the current request became current: the user chose it (moved to it, clicked it), it is the
 * `next` one to look at (the inbox just opened on it, or the user answered the one before it: chosen
 * once the list's pause ends), or it came up `byItself` (the one before it left, or the list was empty).
 */
export type CurrentOrigin = "chosen" | "next" | "byItself";

/** Whether two lists show the same requests in the same places. */
export function sameOrder(before: RequestsBySession, after: RequestsBySession): boolean {
  const was = inboxItems(before).map(keyOf);
  const is = inboxItems(after).map(keyOf);
  return was.length === is.length && was.every((key, index) => key === is[index]);
}

/** Drops what belonged to requests no longer pending (refusals, drafts). */
export function pruneByKeys<T>(
  record: Readonly<Record<RequestKey, T>>,
  bySession: RequestsBySession,
): Readonly<Record<RequestKey, T>> {
  const alive = new Set(inboxItems(bySession).map(keyOf));
  return filterRecord(record, (_, key) => alive.has(key));
}
