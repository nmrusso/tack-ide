import { registerPaneKind } from "@/features/layout";
import { isRunPanelId, PREVIEW_PANEL_ID, runOfPanel } from "@/features/runs/domain/runIds";
import { PREVIEW_PANEL, RUN_PANEL, type PreviewPanelParams, type RunPanelParams } from "@/features/runs/ui/actions/runPanels";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { PreviewPane } from "./PreviewPane";
import { RunPane } from "./RunPane";
import { PreviewHeader, RunHeader } from "./RunPaneHeaders";

/**
 * Registers the run panes (TECHNICAL.md §3.5 Runs): a run's terminal below the focused pane (in the
 * previous run pane's place), its terminal taking the keyboard when focused; the project's preview
 * to its right (its address bar takes the keyboard, `PreviewPane`). Closing either only hides it.
 * Returns the function that unregisters them.
 */
export function registerRunPaneKinds(): () => void {
  const stops = [
    registerPaneKind<RunPanelParams>({
      name: RUN_PANEL,
      owns: isRunPanelId,
      placement: { as: "tool", direction: "below", reuseSameKind: true },
      Pane: RunPane,
      Header: RunHeader,
      focus: (panelId) => {
        useRunsStore.getState().requestFocus(runOfPanel(panelId));
      },
    }),
    registerPaneKind<PreviewPanelParams>({
      name: PREVIEW_PANEL,
      owns: (panelId) => panelId === PREVIEW_PANEL_ID,
      placement: { as: "tool", direction: "right", reuseSameKind: false },
      Pane: PreviewPane,
      Header: PreviewHeader,
    }),
  ];
  return () => {
    for (const stop of stops) stop();
  };
}
