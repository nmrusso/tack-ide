import { act } from "@testing-library/react";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type * as SessionStatusApi from "./sessionStatusApi";

const focusSession = fakeEvent<string>();

/**
 * The mock factory for `vi.mock("@/features/session-status/adapters/sessionStatusApi", …)`: the active session and
 * the notification texts are taken, no session is waiting, and a notification click arrives only
 * through `emitFocusSession`. Call `resetSessionStatusApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof SessionStatusApi>({
  onFocusSession: focusSession.listen,
  nextWaitingSession: () => Promise.resolve(null),
  setActiveSession: () => Promise.resolve(),
  setNotificationTexts: () => Promise.resolve(),
});
export const mockSessionStatusApi = fake.mock;

/** The user clicks a session's notification (`focus-session`), inside `act`. */
export function emitFocusSession(sessionId: string): void {
  act(() => {
    focusSession.emit(sessionId);
  });
}

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetSessionStatusApiFake(): void {
  fake.reset();
  focusSession.reset();
}
