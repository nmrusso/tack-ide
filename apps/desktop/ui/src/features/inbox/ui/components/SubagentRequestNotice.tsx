import { ShieldQuestion } from "lucide-react";
import { useTranslation } from "react-i18next";
import { waitingText } from "@/features/inbox/domain/describeRequest";
import { useInboxStore, useSubagentRequest } from "@/features/inbox/ui/stores/inboxStore";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { goToRequest } from "../actions/inboxActions";

interface SubagentRequestNoticeProps {
  sessionId: string;
  agentId: string;
  className?: string;
}

/**
 * What a waiting subagent asks for, where the subagent is shown (the Subagents tab): Review opens the
 * inbox on it; one that only the terminal takes goes there. Nothing while it asks nothing.
 */
export function SubagentRequestNotice({ sessionId, agentId, className }: SubagentRequestNoticeProps) {
  const { t } = useTranslation();
  const request = useSubagentRequest(sessionId, agentId);
  if (!request) return null;
  const text = waitingText(t, request);
  const inTerminal = request.kind === "openSession";
  return (
    <div
      role="status"
      className={cn("flex min-w-0 items-center gap-2 rounded-sm border border-warning/60 bg-warning/10 px-2 py-1 text-xs text-foreground", className)}
    >
      <ShieldQuestion aria-hidden className="size-3.5 shrink-0 text-warning" />
      <span title={text} className="line-clamp-2 min-w-0 flex-1 break-words">
        {text}
      </span>
      <Button
        type="button"
        variant="outline"
        size="xs"
        onClick={() => {
          if (inTerminal) goToRequest(request);
          else useInboxStore.getState().open({ sessionId, requestId: request.id });
        }}
      >
        {inTerminal ? t("inbox.plan.goToTerminal") : t("inbox.actions.review")}
      </Button>
    </div>
  );
}
