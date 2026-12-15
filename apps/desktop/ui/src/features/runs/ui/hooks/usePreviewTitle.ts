import { useTranslation } from "react-i18next";
import { useRunContext, type RunContext } from "@/features/runs/ui/stores/runContext";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { previewedRun } from "@/features/runs/domain/runs";

/** The run context when it is the project's (the preview follows it), else `null`. */
export function usePaneContext(projectId: string): RunContext | null {
  const active = useRunContext();
  return active?.projectId === projectId ? active : null;
}

/** The preview pane's title: the run it shows. */
export function usePreviewTitle(projectId: string): string {
  const { t } = useTranslation();
  const context = usePaneContext(projectId);
  const runs = useRunsStore((s) => s.runs);
  const followed = useRunsStore((s) => (context ? s.followed[context.worktree] : undefined));
  const run = context ? previewedRun(runs, context.worktree, followed) : undefined;
  return run ? t("runs.preview.title", { name: run.name }) : t("runs.preview.label");
}

