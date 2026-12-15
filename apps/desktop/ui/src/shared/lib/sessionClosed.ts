/**
 * The one session-closed hook (TECHNICAL.md §5): the sessions feature announces every session that
 * goes (closed, suspended, or gone from the backend's list), and each store that keeps something per
 * session forgets it here. `shared` knows no feature, so stores subscribe instead of being called.
 */

type Listener = (sessionId: string) => void;

const listeners = new Set<Listener>();

/** Calls `listener` with every session that closes from now on; returns the function that stops it. */
export function onSessionClosed(listener: Listener): () => void {
  const entry: Listener = (sessionId) => {
    listener(sessionId);
  };
  listeners.add(entry);
  return () => {
    listeners.delete(entry);
  };
}

/** Tells every listener that `sessionId` is gone; one that throws does not stop the others. */
export function announceSessionClosed(sessionId: string): void {
  for (const listener of [...listeners]) {
    try {
      listener(sessionId);
    } catch (error) {
      console.warn("a store could not forget a closed session", error);
    }
  }
}
