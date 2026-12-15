/**
 * Public API of the runs module, for other modules and the composition root.
 *
 * - `useRuns()`: mount once at the root (runs list and events, terminals, previews, run shortcuts).
 * - `registerRunPaneKinds()`: a run's terminal pane and the preview pane in the center grid (the
 *   composition root registers them).
 * - `RunControl`: a session's Run button (its pane header). `RunningSection` / `RunningIndicator`:
 *   every live run in the sidebar, and the mark on a session's or subagent's row while one runs.
 * - `RunSettingsPage`: Project settings → Run, for the work context it is given.
 * - `RunPanelParams` / `PreviewPanelParams`: what their panes are given.
 */
export { useRuns } from "./ui/hooks/useRuns";
export { registerRunPaneKinds } from "./ui/components/runPaneKinds";
export { RunControl } from "./ui/components/RunControl";
export { RunningIndicator } from "./ui/components/RunningIndicator";
export { RunningSection } from "./ui/components/RunningSection";
export { RunSettingsPage } from "./ui/components/RunSettingsPage";
export type { PreviewPanelParams, RunPanelParams } from "./ui/actions/runPanels";
