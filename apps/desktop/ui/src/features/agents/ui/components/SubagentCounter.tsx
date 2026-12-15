import { Bot } from "lucide-react";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { isAgentActive, isAgentFlagged, isAgentWaiting } from "@/features/agents/domain/agentRuns";
import { useAgentsStore, useSessionAgents } from "@/features/agents/ui/stores/agentsStore";
import { Badge } from "@/shared/ui/atoms/badge";

interface SubagentCounterProps {
  sessionId: string;
  className?: string;
}

/**
 * Active subagents of a session, for its tab or sidebar entry (R17): hidden while none runs, in the
 * waiting color when one waits for the user, else alert styled when one is stalled or silent.
 */
export function SubagentCounter({ sessionId, className }: SubagentCounterProps) {
  const { t } = useTranslation();
  const runs = useSessionAgents(sessionId);

  useEffect(() => {
    useAgentsStore.getState().ensureLoaded(sessionId);
  }, [sessionId]);

  const active = runs.filter(isAgentActive).length;
  const flagged = runs.filter(isAgentFlagged).length;
  if (active === 0) return null;

  const waiting = runs.filter(isAgentWaiting).length;
  const label = [
    t("agents.counter.active", { count: active }),
    ...(waiting > 0 ? [t("agents.counter.waiting", { count: waiting })] : []),
    ...(flagged > 0 ? [t("agents.counter.flagged", { count: flagged })] : []),
  ].join(". ");
  return (
    <Badge
      tone={waiting > 0 ? "warning" : flagged > 0 ? "danger" : "neutral"}
      role="status"
      aria-label={label}
      title={label}
      data-alert={flagged > 0}
      className={className}
    >
      <Bot aria-hidden className="size-3" />
      {active}
    </Badge>
  );
}
