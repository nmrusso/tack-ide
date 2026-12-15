/**
 * How the center grid names its panes and panels (TECHNICAL.md §5, Layout), shared by the grid and
 * by what reads or writes a saved arrangement (session sets): a pane is `pane-<uuid>`; it shows a
 * session (panel id = the session's id, component `session`), an empty pane's placeholder
 * (`empty-pane:<uuid>`, component `empty`), or a registered kind's panel (`paneKinds.ts`).
 */

export const SESSION_PANEL = "session";
export const EMPTY_PANEL = "empty";
const EMPTY_PREFIX = "empty-pane:";

/** A new pane id. */
export function newPaneId(): string {
  return `pane-${crypto.randomUUID()}`;
}

/** A new id for an empty pane's placeholder panel. */
export function newEmptyPaneId(): string {
  return `${EMPTY_PREFIX}${crypto.randomUUID()}`;
}

/** Whether a panel id is an empty pane's placeholder. */
export function isEmptyPanePanel(panelId: string): boolean {
  return panelId.startsWith(EMPTY_PREFIX);
}
