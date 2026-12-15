/** The terminal pool key of a run's terminal (one xterm per run, across its restarts). */
export function runTerminalKey(runId: string): string {
  return `run:${runId}`;
}

const RUN_PANEL_PREFIX = "run:";

/** The pane grid's panel id of a run's pane. */
export function runPanelId(runId: string): string {
  return `${RUN_PANEL_PREFIX}${runId}`;
}

export function isRunPanelId(panelId: string): boolean {
  return panelId.startsWith(RUN_PANEL_PREFIX);
}

/** The run a run pane shows (its panel id is `run:<id>`). */
export function runOfPanel(panelId: string): string {
  return panelId.slice(RUN_PANEL_PREFIX.length);
}

/** The panel id of a project's preview pane (one per grid: it follows the context). */
export const PREVIEW_PANEL_ID = "preview:context";
