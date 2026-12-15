import { useEffect } from "react";
import * as api from "@/features/runs/adapters/runsApi";
import { usePreviewsStore } from "@/features/runs/ui/stores/previewsStore";
import { previewOfRun } from "@/features/runs/domain/previews";
import { currentRunContext } from "@/features/runs/ui/stores/runContext";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { previewedRun } from "@/features/runs/domain/runs";
import { isPreviewPaneShown } from "@/features/runs/ui/actions/runPanels";
import { useSessionsStore } from "@/features/sessions";
import { useSubscription } from "@/shared/hooks/useSubscription";
import { watchPortals } from "@/shared/state/overlays";
import { useShortcutHandler } from "@/shared/shortcuts";
import { togglePicking } from "../actions/previewActions";
import { followPreviews } from "../actions/previewHost";
import { followRunTerminals, openContextPreview, startChosenIn, stopRunIn } from "../actions/runActions";

/** The preview the context's preview pane shows now, if it shows one. */
function contextPreviewId(): string | null {
  const context = currentRunContext();
  if (!context || !isPreviewPaneShown(context.projectId)) return null;
  const { runs, followed } = useRunsStore.getState();
  const run = previewedRun(runs, context.worktree, followed[context.worktree]);
  return previewOfRun(usePreviewsStore.getState().previews, run?.id ?? null)?.id ?? null;
}

/**
 * Mount once at the app's root: lists the runs and follows `runs-changed`, attaches each run's
 * output to its terminal, keeps the native previews over their panes (hidden under overlays), and
 * gives the run shortcuts their actions — Run (`F5`) and Stop (`Shift+F5`) in the context, Open
 * preview, Element mode. Shortcuts pressed while a preview's page has the keyboard arrive here too.
 */
export function useRuns(): void {
  useEffect(() => {
    void useRunsStore.getState().load();
  }, []);
  useSubscription(() =>
    api.onRunsChanged((runs) => {
      useRunsStore.getState().setRuns(runs);
    }),
  );
  useEffect(() => followRunTerminals(), []);
  useEffect(() => followPreviews(), []);
  useEffect(() => watchPortals(), []);
  // A session taking the keyboard (click = type) ends a run terminal's claim on it.
  useEffect(
    () =>
      useSessionsStore.subscribe((state, previous) => {
        if (state.focusRequest !== previous.focusRequest && useRunsStore.getState().focusedRunId !== null) {
          useRunsStore.setState({ focusedRunId: null });
        }
      }),
    [],
  );

  useShortcutHandler("run.start", () => {
    const context = currentRunContext();
    if (context) void startChosenIn(context);
  });
  useShortcutHandler("run.stop", () => {
    const context = currentRunContext();
    if (context) void stopRunIn(context);
  });
  useShortcutHandler("preview.open", () => {
    openContextPreview(currentRunContext());
  });
  useShortcutHandler("preview.elementMode", () => {
    const previewId = contextPreviewId();
    if (previewId) void togglePicking(previewId, "element");
    else openContextPreview(currentRunContext());
  });
}
