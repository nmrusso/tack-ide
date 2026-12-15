import type { ActiveSessionPort } from "@/features/session-status";
import { useSessionsStore } from "../stores/sessionsStore";
import { activateSession } from "./workContextActions";

/**
 * The active session as session-status reads it (it sits below sessions): the sessions store's
 * `activeId` (the focused pane's session), and `activateSession` to bring one to the front.
 */
export const activeSessionPort: ActiveSessionPort = {
  activeId: () => useSessionsStore.getState().activeId,
  onChange: (listener) =>
    useSessionsStore.subscribe((state) => {
      listener(state.activeId);
    }),
  activate: activateSession,
};
