/**
 * Public API of the reviews module, for the workbench (TECHNICAL.md §3.5 Reviews).
 *
 * - `ReviewedDiff`: a file's diff whose lines take review comments; it fills the diff pane's `Diff`
 *   slot (`ChangesSlots` of `@/changes`).
 * - `ReviewBar`: the review of a worktree's work (`compact` under a diff); it fills the `Review` slot.
 * - `isWritingComment(sessionId)`: a comment on its work is being written and not saved yet.
 */
export { ReviewBar } from "./ui/components/ReviewBar";
export { ReviewedDiff } from "./ui/components/ReviewedDiff";
export { isWritingComment } from "./ui/stores/reviewsStore";
