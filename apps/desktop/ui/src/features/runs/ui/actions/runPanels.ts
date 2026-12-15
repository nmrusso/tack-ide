import { isPaneShown, openPane, removePane } from "@/features/layout";
import { PREVIEW_PANEL_ID, runPanelId } from "../../domain/runIds";

/**
 * The runs' panes in the center grid (TECHNICAL.md §3.5 Runs, §5 Layout), opened through the layout
 * ports: a run's terminal (`run:<id>`, below the focused pane, where the previous run pane was) and
 * the project's preview (`preview:context`, to its right; it follows the context's run). They are
 * not restored with the saved arrangement (runs are not).
 */
export const RUN_PANEL = "run";
export const PREVIEW_PANEL = "preview";

/** What a run pane is given. */
export interface RunPanelParams {
  runId: string;
}

/** What the preview pane is given. */
export interface PreviewPanelParams {
  projectId: string;
}

/** Shows a run's pane in its project's grid; `focus`: its pane becomes the focused one. */
export function showRunPane(projectId: string, runId: string, options: { focus: boolean }): void {
  const params: RunPanelParams = { runId };
  openPane(runPanelId(runId), { projectId, params, focus: options.focus });
}

/** A run went (forgotten): its pane goes. */
export function closeRunPane(runId: string): void {
  removePane(runPanelId(runId));
}

/** Shows a project's preview pane. */
export function showPreviewPane(projectId: string, options: { focus: boolean }): void {
  const params: PreviewPanelParams = { projectId };
  openPane(PREVIEW_PANEL_ID, { projectId, params, focus: options.focus });
}

/** Whether a project's grid shows its preview pane. */
export function isPreviewPaneShown(projectId: string): boolean {
  return isPaneShown(PREVIEW_PANEL_ID, projectId);
}
