/**
 * The active session, as the rest of the app sees it. There is one source of truth: the sessions
 * store's `activeId` (the session of the focused pane), which this feature reads through this port
 * (sessions sit above it; the composition root passes `activeSessionPort` from `@/features/sessions`).
 */
export interface ActiveSessionPort {
  /** The session the user looks at now (the focused pane's); `null` when none. */
  activeId: () => string | null;
  /** Calls `listener` with the active session on every change of the sessions; returns the stop. */
  onChange: (listener: (activeId: string | null) => void) => () => void;
  /** Brings a session to the front: shown in its pane (or the focused one), its terminal focused. */
  activate: (sessionId: string) => void;
}
