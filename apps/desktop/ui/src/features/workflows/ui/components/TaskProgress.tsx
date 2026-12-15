import { Trans, useTranslation } from "react-i18next";
import type { TaskProgressView } from "@/bindings";
import { InlineMarkdown, plainInlineText } from "@/features/files";
import { cn } from "@/shared/lib/utils";
import { ProgressBar } from "@/shared/ui/atoms/progress-bar";

interface TaskProgressProps {
  progress: TaskProgressView;
  className?: string;
}

/** `done/total` as a progress bar, with the blocked count and the current (`[>]`) task. */
export function TaskProgress({ progress, className }: TaskProgressProps) {
  const { t } = useTranslation();
  const { done, total, blocked } = progress;
  const current = progress.current ?? null;

  return (
    <div className={cn("flex flex-col gap-1 text-xs", className)}>
      <div className="flex items-center gap-2">
        <ProgressBar
          label={t("workflows.progress.label")}
          value={done}
          max={total}
          valueText={t("workflows.progress.summary", { done, total })}
          className="flex-1"
        />
        <span className="font-mono tabular-nums text-foreground">
          {t("workflows.progress.count", { done, total })}
        </span>
        {blocked > 0 && (
          <span className="text-destructive">{t("workflows.progress.blocked", { count: blocked })}</span>
        )}
      </div>
      <p className="truncate text-muted-foreground" title={current === null ? undefined : plainInlineText(current)}>
        {current === null ? (
          t("workflows.progress.noCurrent")
        ) : (
          <Trans i18nKey="workflows.progress.current" values={{ task: current }} components={{ task: <InlineMarkdown text={current} /> }} />
        )}
      </p>
    </div>
  );
}
