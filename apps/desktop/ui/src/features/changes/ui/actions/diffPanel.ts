import { openPane, removePane } from "@/features/layout";
import { useChangesStore } from "../stores/changesStore";
import { useDiffWindowStore } from "../stores/diffWindowStore";

/**
 * The open diff's pane in the center grid (TECHNICAL.md §5, Layout): one panel, `diff:changes`. The
 * changes store says whether a diff is open and the diff window store whether it is popped out (its
 * own window: no pane then); the pane follows them through the layout ports while the grid is up.
 */
export const DIFF_PANEL = "diff";
export const DIFF_PANEL_ID = "diff:changes";

/** The pane went (another document took its place): the diff closes, unless it lives on in its window. */
export function releaseDiffPane(): void {
  if (useChangesStore.getState().diff && !useDiffWindowStore.getState().open) useChangesStore.getState().closeDiff();
}

/** Closing the pane closes the diff (the pane follows). */
export function closeDiffPane(): void {
  useChangesStore.getState().closeDiff();
}

/**
 * Keeps the diff's pane in step while the grid is up: a diff opened (another file) shows and takes
 * the keyboard, a closed or popped-out one loses its pane, one popped back in shows again. Returns
 * the stop.
 */
export function followDiff(): () => void {
  const poppedOut = () => useDiffWindowStore.getState().open;
  const show = () => {
    openPane(DIFF_PANEL_ID, { focus: true });
  };
  const stopChanges = useChangesStore.subscribe((state, previous) => {
    if (state.diff === null && previous.diff !== null) removePane(DIFF_PANEL_ID);
    else if (state.diff !== null && state.diff.source.key !== previous.diff?.source.key && !poppedOut()) show();
  });
  const stopWindow = useDiffWindowStore.subscribe((state, previous) => {
    if (state.open === previous.open) return;
    if (state.open) removePane(DIFF_PANEL_ID);
    else if (useChangesStore.getState().diff !== null) show();
  });
  return () => {
    stopChanges();
    stopWindow();
  };
}
