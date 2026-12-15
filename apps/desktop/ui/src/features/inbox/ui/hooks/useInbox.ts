import { useEffect } from "react";
import * as api from "@/features/inbox/adapters/inboxApi";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { onFocusSession } from "@/features/session-status";
import { useSubscription } from "@/shared/hooks/useSubscription";

/**
 * App-level wiring of the inbox (M10): lists every pending request, follows
 * `pending-requests-changed`, and a click on a session's OS notification opens the inbox on its
 * first request it can answer (the session itself comes to the front as always). Mount once, at the
 * app's root.
 */
export function useInbox(): void {
  useEffect(() => {
    void useInboxStore.getState().load();
  }, []);

  useSubscription(() =>
    api.onPendingRequestsChanged((change) => {
      useInboxStore.getState().apply(change);
    }),
  );

  useSubscription(() =>
    onFocusSession((sessionId) => {
      const { bySession, open } = useInboxStore.getState();
      const first = (bySession[sessionId] ?? []).find((request) => request.kind !== "openSession");
      if (first) open({ sessionId, requestId: first.id });
    }),
  );
}
