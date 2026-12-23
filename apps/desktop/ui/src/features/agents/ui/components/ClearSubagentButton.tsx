import { X } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AgentRun } from "@/features/agents/domain/types";
import { isAgentClearable, isAgentFlagged } from "@/features/agents/domain/agentRuns";
import { useAgentsStore } from "@/features/agents/ui/stores/agentsStore";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { agentLabel } from "../../domain/describeAgentRun";

interface ClearSubagentButtonProps {
  run: AgentRun;
  /**
   * In a list: an icon alone, and an ended one's shows only on hover of its `group/subagent` row, or on
   * focus. Anywhere else it says "Clear": an × by itself would read as closing what is on screen.
   */
  inRow?: boolean;
  className?: string;
}

/**
 * Takes a subagent out of the lists; nothing for one at work or waiting for the user. A stalled or
 * silent one's is always in sight, and says that it does not stop the subagent (Claude does not
 * allow that from outside), which is back if it works again. Goes next to the row's own button,
 * never inside it.
 */
export function ClearSubagentButton({ run, inRow = false, className }: ClearSubagentButtonProps) {
  const { t } = useTranslation();
  if (!isAgentClearable(run)) return null;
  const flagged = isAgentFlagged(run);
  const name = agentLabel(t, run);
  const label = flagged ? t("agents.clear.fromList", { name }) : t("agents.sidebar.clear", { name });
  return (
    <Button
      variant="ghost"
      size={inRow ? "icon-xs" : "xs"}
      aria-label={label}
      title={flagged ? t("agents.clear.fromListHint") : label}
      onClick={() => {
        void useAgentsStore.getState().dismiss(run.sessionId, run.id);
      }}
      className={cn(inRow && !flagged && "opacity-0 group-hover/subagent:opacity-100 focus-visible:opacity-100", className)}
    >
      <X aria-hidden />
      {!inRow && t("agents.clear.short")}
    </Button>
  );
}
