import { create } from "zustand";
import type { DiffWindowFailure } from "@/features/changes/domain/types";

/**
 * The diff popped out (TECHNICAL.md §5, Diff pane), as the main window sees it. While its window is
 * open the diff shows there instead of in a pane: opening a file's diff (Changes, a review comment,
 * the gutter) sends it to that window, which reloads on changes and takes review comments like the
 * pane. Closing the window closes the diff; the next one opens in a pane again. Popping out and
 * following the window are the `diffWindow` actions'; this store only keeps where things stand.
 */
interface DiffWindowState {
  /** The diff's window is open (or opening). */
  open: boolean;
  /** Stops following the stores and the window's events; `null` while nothing is followed. */
  stopFollowing: (() => void) | null;
  /** Why the last pop-out failed (`null`: it did not); the UI says it in the user's language. */
  failure: DiffWindowFailure | null;
}

export const useDiffWindowStore = create<DiffWindowState>()(() => ({ open: false, stopFollowing: null, failure: null }));
