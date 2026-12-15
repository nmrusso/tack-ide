/**
 * Public API of the changes module, for other modules and the composition root.
 *
 * - `ChangesPanel`: the Changes tab of the right panel.
 * - `registerDiffPaneKind(slots)`: the open diff's pane kind in the center grid (the composition root
 *   registers it); the diff's pane follows the changes store from then on. `DiffWindow` (with the same
 *   `slots`) is the popped-out diff's window, and `isDiffWindow()` tells whether this webview is it.
 * - `ChangesSlots` (`DiffBodyProps`, `WorktreeReviewProps`, `ContextPullRequestProps`): what the workbench
 *   puts in the diff pane and the Changes tab (the reviews' diff and review bar, the pull request's line); `useDiffWindowReview()`: inside the
 *   popped-out diff, whose work its reviews are about.
 * - `useChangesStore` / `useDiffWindowStore` / `popOutDiff`: the open diff, and its own window.
 * - For the reviews: `DiffView` (with `DiffViewHandle`, `RevealRequest`, `DiffAnnotations`,
 *   `DiffBlock`, `DiffEditorSide`), `DiffMode`, `DiffSource` and the diff of a listed change
 *   (`uncommittedDiff`, `onBranchDiff`).
 * - For the pull requests: what a pushed branch changes (`usePushedChanges`), its files' diff
 *   (`pushedDiff`), and how a list of files (`FileChangeList`) or a failed read (`ChangesErrorMessage`) shows.
 * - For the workbench: the editor gutter of the lines changed since `HEAD` (`useLineChangesGutter`)
 *   and the file tree's git colors of a folder's worktree (`useGitDecorations`).
 */
export { ChangesPanel } from "./ui/components/ChangesPanel";
export { registerDiffPaneKind } from "./ui/components/diffPaneKind";
export { DiffWindow } from "./ui/components/DiffWindow";
export { isDiffWindow } from "./adapters/diffWindowApi";
export type { ChangesSlots, ContextPullRequestProps, DiffBodyProps, WorktreeReviewProps } from "./ui/components/changesSlots";
export { useDiffWindowReview } from "./ui/hooks/diffWindowReview";
export type { DiffMode } from "./domain/types";
export { useChangesStore } from "./ui/stores/changesStore";
export { popOutDiff } from "./ui/actions/diffWindow";
export { useDiffWindowStore } from "./ui/stores/diffWindowStore";
export { DiffView, type DiffViewHandle, type RevealRequest } from "./ui/components/DiffView";
export type { DiffAnnotations, DiffBlock, DiffEditorSide } from "./domain/types";
export { onBranchDiff, pushedDiff, uncommittedDiff, type DiffSource } from "./domain/diffSources";
export { useLineChangesGutter } from "./ui/hooks/useLineChangesGutter";
export { useGitDecorations } from "./ui/hooks/useWorktreeFileStatus";
export { usePushedChanges } from "./ui/hooks/usePushedChanges";
export { FileChangeList } from "./ui/components/FileChangeList";
export { ChangesErrorMessage } from "./ui/components/ChangesErrorMessage";
