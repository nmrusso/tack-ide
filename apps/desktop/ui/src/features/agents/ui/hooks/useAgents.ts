import { useEffect } from "react";
import * as api from "@/features/agents/adapters/agentsApi";
import { useAgentsStore } from "@/features/agents/ui/stores/agentsStore";
import { useSessionsStore } from "@/features/sessions";
import { useSubscription } from "@/shared/hooks/useSubscription";

/**
 * App-level wiring of subagents (R17): follows `agents-changed` for every session; switching
 * sessions drops the subagent selection (its transcript closes). The silent-subagent notification
 * text is sent with the others (`useSessionActivity`). Mount once, at the app's root.
 */
export function useAgents(): void {
  useEffect(
    () =>
      useSessionsStore.subscribe((state, previous) => {
        const { selected, select } = useAgentsStore.getState();
        if (state.activeId !== previous.activeId && selected && selected.sessionId !== state.activeId) {
          select(selected.sessionId, null);
        }
      }),
    [],
  );

  useSubscription(() =>
    api.onAgentsChanged((change) => {
      useAgentsStore.getState().apply(change);
    }),
  );
}
