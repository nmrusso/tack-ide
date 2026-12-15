import { commands, type RestoreSessionCommand } from "@/bindings";
import { byteOutputChannel, type ByteOutputListener } from "@/shared/adapters/outputChannel";
import type { RestorableSession, RestoredSession } from "../domain/types";

/**
 * Restore of the sessions the previous run left open. Kept apart from the sessions API of M1 so
 * both land without touching each other; they can be folded into one file after the merge.
 */

/** Whether a rejection is the backend's `SessionCommandError` (one guard for the whole module). */
export { isSessionCommandError } from "./sessionsApi";

/** The sessions the previous run left open, in tab order, each saying whether it can be restored. */
export function listRestorableSessions(): Promise<RestorableSession[]> {
  return commands.listRestorableSessions();
}

/**
 * Resumes one session of the previous run in a new terminal (its project is reopened if needed).
 * Its raw output arrives in `onOutput` from the first byte, possibly before this resolves. Rejects
 * with a `SessionCommandError` (`notRestorable`, `storageReadOnly`…).
 */
export function restoreSession(
  request: RestoreSessionCommand,
  onOutput: ByteOutputListener,
): Promise<RestoredSession> {
  return commands.restoreSession(request, byteOutputChannel(onOutput));
}

/** Closes sessions of the previous run the user chose not to restore: they are not offered again. */
export async function discardRestorableSessions(sessionIds: string[]): Promise<void> {
  await commands.discardRestorableSessions({ sessionIds });
}
