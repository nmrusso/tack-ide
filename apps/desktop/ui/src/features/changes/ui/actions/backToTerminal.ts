import { focusActiveSession } from "@/features/sessions";
import { restoreMaximizedPane } from "@/features/layout";

/**
 * `Esc` in the diff: restores the pane first when it is maximized (the diff keeps the keyboard), else
 * gives the keyboard back to the active session's terminal (click = type), if there is one.
 */
export function backToTerminal(): void {
  if (restoreMaximizedPane()) return;
  focusActiveSession();
}
