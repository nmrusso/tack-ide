import { useTranslation } from "react-i18next";
import type { TaskProgressView } from "@/bindings";
import { Badge } from "@/shared/ui/atoms/badge";

interface WorkflowProgressBadgeProps {
  progress: TaskProgressView;
  className?: string;
}

/** A tiny `3/8` chip of a task list's progress, for session tabs and lists. Nothing for an empty list. */
export function WorkflowProgressBadge({ progress, className }: WorkflowProgressBadgeProps) {
  const { t } = useTranslation();
  const { done, total, blocked } = progress;
  if (total === 0) return null;
  const complete = done === total;
  const hasBlocked = blocked > 0;

  return (
    <Badge
      variant="outline"
      size="xs"
      tone={hasBlocked ? "danger" : complete ? "success" : "neutral"}
      aria-label={t("workflows.badge.label", { done, total })}
      title={t("workflows.badge.label", { done, total })}
      data-complete={complete}
      data-blocked={hasBlocked}
      className={className}
    >
      {t("workflows.progress.count", { done, total })}
    </Badge>
  );
}
