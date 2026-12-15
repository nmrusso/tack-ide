import type { ComponentType, Ref } from "react";
import type { DiffMode } from "@/features/changes/domain/types";
import type { DiffSource } from "@/features/changes/domain/diffSources";
import type { DiffViewHandle } from "./DiffView";

/** What shows a file's diff in the diff pane (its texts read; the layout and "Wrap" as chosen). */
export interface DiffBodyProps {
  source: DiffSource;
  original: string;
  modified: string;
  mode: DiffMode;
  /** Long lines wrap (the diff's "Wrap" toggle). */
  wrap?: boolean;
  onEscape?: () => void;
  /** Receives the diff view's handle (its pane gives it the keyboard). */
  diffRef?: Ref<DiffViewHandle> | undefined;
}

/** What the review of a worktree's work shows with: `compact` under a diff, full in the Changes tab. */
export interface WorktreeReviewProps {
  /** The worktree root the review is about, as Changes reports it. */
  worktreePath: string;
  compact?: boolean;
}

/** Where the Changes tab looks, for what is said about its branch's pull request. */
export interface ContextPullRequestProps {
  projectId: string;
  directory: string;
}

/**
 * What features above changes add to its UI (slots; TECHNICAL.md §5): the workbench fills them with
 * the reviews' and the pull requests' pieces. Unfilled, the diff is the plain diff view and there is no
 * review nor pull request.
 */
export interface ChangesSlots {
  /** Shows a file's diff instead of the plain view (the reviews': comments on its lines). */
  Diff?: ComponentType<DiffBodyProps>;
  /** The review of a worktree: under the diff (`compact`) and above the Changes tab's lists. */
  Review?: ComponentType<WorktreeReviewProps>;
  /** One line about the pull request of the branch shown, above the Changes tab's lists. */
  PullRequest?: ComponentType<ContextPullRequestProps>;
}

/** No slot filled: the plain diff, no review, no pull request. */
export const NO_CHANGES_SLOTS: ChangesSlots = {};
