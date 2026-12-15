import type { ChangesSlots } from "@/features/changes";
import { PullRequestLine } from "@/features/pulls";
import { ReviewBar, ReviewedDiff } from "@/features/reviews";

/**
 * What the reviews and the pull requests bring to the changes UI (slots; TECHNICAL.md §5): the diff
 * whose lines take comments, the review bar (under the diff, compact; above the Changes tab's lists),
 * and the line about the branch's pull request above those lists. The diff
 * pane, its popped-out window and the Changes tab get them.
 */
export const CHANGES_SLOTS: ChangesSlots = { Diff: ReviewedDiff, Review: ReviewBar, PullRequest: PullRequestLine };
