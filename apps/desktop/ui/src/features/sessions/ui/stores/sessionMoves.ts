/**
 * The session-moved hook (TECHNICAL.md §3.5 Context, "Following the session"): the sessions feature
 * announces every move of a session's main agent (hook cwd, `EnterWorktree`) before it records the new
 * location, so a listener still reads where the session was. The workbench listens: the panels follow
 * the session they show. Sessions know nothing of them.
 */

type Listener = (sessionId: string, to: string) => void;

const listeners = new Set<Listener>();

/** Calls `listener` with every move from now on; returns the function that stops it. */
export function onSessionMoved(listener: Listener): () => void {
  const entry: Listener = (sessionId, to) => {
    listener(sessionId, to);
  };
  listeners.add(entry);
  return () => {
    listeners.delete(entry);
  };
}

/** Tells every listener that `sessionId` moved to `to`; one that throws does not stop the others. */
export function announceSessionMoved(sessionId: string, to: string): void {
  for (const listener of [...listeners]) {
    try {
      listener(sessionId, to);
    } catch (error) {
      console.warn("a listener could not follow a session's move", error);
    }
  }
}
