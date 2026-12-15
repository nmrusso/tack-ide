import type { PendingRequest } from "@/features/inbox/domain/types";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { showSession, showSubagent } from "@/features/agents";

/**
 * Goes to a request's session: the inbox closes, the session shows with its terminal focused (where
 * a plan is approved, or a Codex session answered), and its subagent is selected when one asks.
 */
export function goToRequest(request: PendingRequest): void {
  useInboxStore.getState().close();
  if (request.agentId === null) showSession(request.sessionId);
  else showSubagent(request.sessionId, request.agentId);
}
