import { Globe, SquareTerminal } from "lucide-react";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { StatusDot } from "@/shared/ui/atoms/status-dot";
import { RUN_STATUS_TONE, useRunTitle } from "../hooks/runText";
import { usePreviewTitle } from "../hooks/usePreviewTitle";

/** A run pane's title in its header: terminal icon, configuration · worktree, status dot. */
export function RunPaneTitle({ runId }: { runId: string }) {
  const run = useRunsStore((s) => s.runs.find((r) => r.id === runId));
  const title = useRunTitle(run);
  return (
    <span className="flex min-w-0 flex-1 items-center gap-1.5" title={title}>
      <SquareTerminal aria-hidden className="size-3.5 shrink-0 text-muted-foreground" />
      <span className="min-w-0 truncate">{title}</span>
      {run && <StatusDot tone={RUN_STATUS_TONE[run.status]} />}
    </span>
  );
}

/** The preview pane's title in its header. */
export function PreviewPaneTitle({ projectId }: { projectId: string }) {
  const title = usePreviewTitle(projectId);
  return (
    <span className="flex min-w-0 flex-1 items-center gap-1.5" title={title}>
      <Globe aria-hidden className="size-3.5 shrink-0 text-sky-500" />
      <span className="min-w-0 truncate">{title}</span>
    </span>
  );
}
