import { useTranslation } from "react-i18next";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { isRunLive } from "@/features/runs/domain/runs";
import { cn } from "@/shared/lib/utils";
import { formatList } from "@/shared/lib/list";
import { LabeledIcon } from "@/shared/ui/atoms/labeled-icon";

/**
 * A small mark on a session's (or subagent's) sidebar row while programs it started run: a green
 * dot (amber while one stops), the names in its tooltip. Nothing when none runs.
 */
export function RunningIndicator({
  sessionId,
  subagentId = null,
  className,
}: {
  sessionId: string;
  subagentId?: string | null;
  className?: string;
}) {
  const { t, i18n } = useTranslation();
  const runs = useRunsStore((s) => s.runs);
  const mine = runs.filter((run) => run.sessionId === sessionId && run.subagentId === subagentId && isRunLive(run));
  if (mine.length === 0) return null;
  const label = t("runs.indicator.label", { count: mine.length, names: formatList(mine.map((run) => run.name), i18n.language, "unit") });
  const stopping = mine.every((run) => run.status === "stopping");
  return (
    <LabeledIcon label={label} data-running-indicator="" className={className}>
      <span
        aria-hidden
        className={cn(
          "size-0 border-y-[3.5px] border-l-[5px] border-y-transparent",
          stopping ? "border-l-warning" : "border-l-success",
        )}
      />
    </LabeledIcon>
  );
}
