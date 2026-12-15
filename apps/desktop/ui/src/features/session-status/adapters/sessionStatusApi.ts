import { type AppNotificationTexts, commands, events } from "@/bindings";

/** Calls `listener` when the user clicks a session's OS notification (`focus-session`). */
export function onFocusSession(listener: (sessionId: string) => void): Promise<() => void> {
  return events.focusSession.listen((event) => {
    listener(event.payload.sessionId);
  });
}

/** The next session waiting for the user after `activeSessionId`, in tab order; `null` when none. */
export function nextWaitingSession(activeSessionId: string | null): Promise<string | null> {
  return commands.nextWaitingSession({ activeSessionId });
}

/** Tells the backend which session the user looks at (it gets no OS notifications). */
export async function setActiveSession(sessionId: string | null): Promise<void> {
  await commands.setActiveSession({ sessionId });
}

/**
 * Every OS notification text in the user's language (the sessions' and the silent subagents');
 * none is shown until they are set.
 */
export function setNotificationTexts(texts: AppNotificationTexts): Promise<void> {
  return commands.setNotificationTexts(texts);
}
