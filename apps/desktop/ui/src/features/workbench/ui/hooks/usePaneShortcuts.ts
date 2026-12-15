import { useEffect } from "react";
import { useSessionsUiStore } from "@/features/sessions";
import { togglePaneMaximized } from "@/features/layout";
import { registerShortcutHandler, type ShortcutId } from "@/shared/shortcuts";
import { closePane, focusAdjacentPane, splitFocusedPane } from "../actions/paneGrid";

const PANE_SHORTCUTS: [ShortcutId, () => void][] = [
  ["pane.splitRight", () => { splitFocusedPane("right"); }],
  ["pane.splitDown", () => { splitFocusedPane("down"); }],
  ["pane.focusLeft", () => { focusAdjacentPane("left"); }],
  ["pane.focusRight", () => { focusAdjacentPane("right"); }],
  ["pane.focusUp", () => { focusAdjacentPane("up"); }],
  ["pane.focusDown", () => { focusAdjacentPane("down"); }],
  ["pane.close", () => { closePane(); }],
  ["pane.maximize", () => { togglePaneMaximized(); }],
];

/** Gives the pane actions (split, focus, close, maximize) their handlers while the grid is up and no dialog is. */
export function usePaneShortcuts(): void {
  const dialogOpen = useSessionsUiStore((s) => s.dialogOpen);
  useEffect(() => {
    if (dialogOpen) return;
    const unregister = PANE_SHORTCUTS.map(([id, run]) => registerShortcutHandler(id, run));
    return () => {
      for (const stop of unregister) stop();
    };
  }, [dialogOpen]);
}
