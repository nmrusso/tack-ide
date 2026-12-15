import { Play } from "lucide-react";
import { useEffect, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/shared/ui/atoms/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from "@/shared/ui/atoms/dropdown-menu";
import { chosenConfiguration, configurationsKey, isRunLive, NO_CONFIGURATIONS } from "../../domain/runs";
import type { RunView } from "../../domain/types";
import { retryPreview } from "../actions/previewHost";
import { ensureConfigurations, focusAfterRunMenu, restartRunById, startRunIn } from "../actions/runActions";
import { useWorktreeLabel } from "../hooks/runText";
import { usePreviewsStore } from "../stores/previewsStore";
import type { RunContext } from "../stores/runContext";
import { useRunsStore } from "../stores/runsStore";
import { ConfigurationMenuItems } from "./RunControl";

/** What the pane says instead of a page: nothing runs here yet (start it), it is starting, it ended. */
export function PreviewNoPage({ context, run }: { context: RunContext; run: RunView | undefined }) {
  const { t } = useTranslation();
  const worktree = useWorktreeLabel(context.projectId, context.worktree);
  const listed = useRunsStore((s) => s.configurations[configurationsKey(context.projectId, context.worktree)]);
  const chosenKey = useRunsStore((s) => s.chosen[context.projectId]);
  const failure = usePreviewsStore((s) => (run ? s.openFailures[run.id] : undefined));
  useEffect(() => {
    ensureConfigurations(context.projectId, context.worktree);
  }, [context.projectId, context.worktree]);
  const chosen = chosenConfiguration(listed?.items ?? NO_CONFIGURATIONS, chosenKey);

  let text: string;
  let action: ReactNode = null;
  if (run && failure !== undefined) {
    text = t("runs.preview.openFailed", { reason: t(`runs.errors.${failure}`, { detail: "" }) });
    action = (
      <Button size="sm" variant="outline" onClick={() => { retryPreview(run.id); }}>
        {t("common.retry")}
      </Button>
    );
  } else if (run && isRunLive(run)) {
    text = run.status === "running" && run.url === null && run.port === null ? t("runs.preview.noUrl", { name: run.name }) : t("runs.preview.starting", { name: run.name });
  } else if (run) {
    text = t("runs.preview.ended", { name: run.name });
    action = (
      <Button size="sm" onClick={() => { void restartRunById(run.id); }}>
        <Play aria-hidden className="fill-current" />
        {t("runs.preview.startAgain", { name: run.name })}
      </Button>
    );
  } else {
    text = t("runs.preview.noRun", { worktree });
    action = chosen ? (
      <Button size="sm" onClick={() => { void startRunIn(context, chosen.key); }}>
        <Play aria-hidden className="fill-current" />
        {t("runs.preview.startHere", { name: chosen.name })}
      </Button>
    ) : null;
  }
  return (
    <div className="flex h-full flex-col items-center justify-center gap-3 p-4 text-center text-sm text-muted-foreground">
      <p role="status">{text}</p>
      <div className="flex flex-wrap items-center justify-center gap-2">
        {action}
        <DropdownMenu
          onOpenChange={(open) => {
            if (open) void useRunsStore.getState().loadConfigurations(context.projectId, context.worktree);
          }}
        >
          <DropdownMenuTrigger asChild>
            <Button size="sm" variant="ghost">
              {t("runs.preview.chooseRun")}
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="center" onCloseAutoFocus={focusAfterRunMenu}>
            <ConfigurationMenuItems context={context} />
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>
  );
}
