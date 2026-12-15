import * as api from "@/features/session-status/adapters/sessionStatusApi";
import type { ActiveSessionPort } from "@/features/session-status/domain/types";

/**
 * The active session's use cases (TECHNICAL.md §5): tell the backend which session the user looks at
 * (that session gets no OS notifications) and turn focus requests (a click on an OS notification,
 * `Ctrl+Shift+J`) into activations through the `ActiveSessionPort` sessions provide.
 */

/**
 * Reports the active session now and whenever the focused pane's session changes (that session gets
 * no OS notifications), once per change. Returns the function that stops it.
 */
export function followActiveSession(port: ActiveSessionPort): () => void {
  /** What the backend was last told; `undefined` until told once. */
  let reported: string | null | undefined;
  const report = (sessionId: string | null) => {
    if (reported === sessionId) return;
    reported = sessionId;
    api.setActiveSession(sessionId).catch((error: unknown) => {
      console.warn("cannot report the active session", error);
    });
  };
  report(port.activeId());
  return port.onChange(report);
}

/**
 * `Ctrl+Shift+J`: asks the backend for the next waiting session after the active one and brings it
 * to the front. Resolves to its id, or `null` when no other session waits.
 */
export async function focusNextWaitingSession(port: ActiveSessionPort): Promise<string | null> {
  try {
    const next = await api.nextWaitingSession(port.activeId());
    if (next !== null) port.activate(next);
    return next;
  } catch (error) {
    console.warn("cannot find the next waiting session", error);
    return null;
  }
}
