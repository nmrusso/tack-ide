import { useSubscription } from "@/shared/hooks/useSubscription";
import { onSessionChanged } from "../../adapters/sessionsApi";
import { useSessionsStore } from "../stores/sessionsStore";
import { handleSessionChange, loadSessions } from "../actions/sessionActions";

/** Listens first, then lists: a change made in between is not lost. */
function followSessions(signal: AbortSignal): Promise<() => void> {
  const wanted = () => !signal.aborted;
  const listening = onSessionChanged(handleSessionChange);
  void listening
    .catch(() => undefined)
    .then(async () => {
      if (!wanted()) return;
      await loadSessions();
      // Once listed, a saved pane layout can tell the sessions that are gone.
      if (wanted()) useSessionsStore.getState().setLoaded();
    });
  return listening;
}

/**
 * Follows the backend's session changes while mounted and lists the open sessions once listening
 * (or once listening failed).
 */
export function useSessionsEvents(): void {
  useSubscription(followSessions);
}
