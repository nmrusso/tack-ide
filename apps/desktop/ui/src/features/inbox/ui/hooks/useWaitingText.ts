import { useTranslation } from "react-i18next";
import { waitingText } from "@/features/inbox/domain/describeRequest";
import { useSubagentRequest } from "@/features/inbox/ui/stores/inboxStore";

/** What a subagent waits for the user for ("Waiting for you: Bash: pnpm test"); `null` while it asks nothing. */
export function useWaitingText(sessionId: string, agentId: string): string | null {
  const { t } = useTranslation();
  const request = useSubagentRequest(sessionId, agentId);
  return request ? waitingText(t, request) : null;
}
