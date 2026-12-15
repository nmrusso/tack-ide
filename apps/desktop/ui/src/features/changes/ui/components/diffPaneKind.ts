import type { IDockviewPanelProps } from "dockview-react";
import { createElement } from "react";
import { registerPaneKind } from "@/features/layout";
import { closeDiffPane, DIFF_PANEL, DIFF_PANEL_ID, followDiff, releaseDiffPane } from "@/features/changes/ui/actions/diffPanel";
import { NO_CHANGES_SLOTS, type ChangesSlots } from "./changesSlots";
import { DiffHeader, DiffPanel } from "./DiffPanes";

/**
 * Registers the open diff's pane (TECHNICAL.md §5, Layout): beside the focused pane, reusable by
 * another document; losing or closing it closes the diff (unless it is popped out). Focusing it gives
 * the diff the keyboard (`DiffPanel`). `slots`: what the workbench puts in it (the reviews' diff and
 * review bar; none: the plain diff). Returns the function that unregisters it.
 */
export function registerDiffPaneKind(slots: ChangesSlots = NO_CHANGES_SLOTS): () => void {
  /** The diff's pane with this registration's slots filled. */
  const SlottedDiffPanel = (props: IDockviewPanelProps) => createElement(DiffPanel, { ...props, slots });
  return registerPaneKind({
    name: DIFF_PANEL,
    owns: (panelId) => panelId === DIFF_PANEL_ID,
    placement: { as: "document" },
    Pane: SlottedDiffPanel,
    Header: DiffHeader,
    reusable: () => true,
    release: releaseDiffPane,
    close: closeDiffPane,
    follow: followDiff,
  });
}
