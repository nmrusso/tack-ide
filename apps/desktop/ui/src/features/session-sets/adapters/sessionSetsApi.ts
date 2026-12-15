import { commands, events } from "@/bindings";
import type { SessionSetRestore, SessionSetView } from "@/features/session-sets/domain/types";

/**
 * Session sets (TECHNICAL.md §3.5 "Session sets"): a project's open sessions put away under a name
 * and brought back later, or one session saved for later. Rejections are the backend's `SessionCommandError` (`isSessionCommandError`).
 */

/** A project's sets and sessions saved for later, most recently saved first. */
export function listSessionSets(projectId: string): Promise<SessionSetView[]> {
  return commands.listSessionSets({ projectId });
}

/**
 * Saves the project's open sessions as a new set with the panes' arrangement (`layoutJson`, naming
 * sessions by id); with `closeSessions` they are then closed (parking).
 */
export function saveSessionSet(request: {
  projectId: string;
  name: string;
  layoutJson: string;
  closeSessions: boolean;
}): Promise<SessionSetView> {
  return commands.saveSessionSet(request);
}

/** Saves one open session for later under its own name, then closes it (it alone). */
export function saveSessionForLater(sessionId: string): Promise<SessionSetView> {
  return commands.saveSessionForLater({ sessionId });
}

/** Saves the project's open sessions into an existing set, in place of what it held. */
export function updateSessionSet(request: {
  setId: string;
  layoutJson: string;
  closeSessions: boolean;
}): Promise<SessionSetView> {
  return commands.updateSessionSet(request);
}

export function renameSessionSet(setId: string, name: string): Promise<SessionSetView> {
  return commands.renameSessionSet({ setId, name });
}

export async function deleteSessionSet(setId: string): Promise<void> {
  await commands.deleteSessionSet({ setId });
}

/**
 * One session per entry (the one it was saved from; a new one while that is open), awaiting its launch (the caller launches each: `restoreSession` for
 * `resume`, `restartSession` for `fresh`). With `forget` the set is deleted.
 */
export function restoreSessionSet(setId: string, forget: boolean): Promise<SessionSetRestore> {
  return commands.restoreSessionSet({ setId, forget });
}

/** Calls `listener` with the project whose sets changed. Resolves to the unsubscribe function. */
export function onSessionSetsChanged(listener: (projectId: string) => void): Promise<() => void> {
  return events.sessionSetsChanged.listen((event) => {
    listener(event.payload.projectId);
  });
}
