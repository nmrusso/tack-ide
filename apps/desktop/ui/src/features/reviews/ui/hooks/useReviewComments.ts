import { useEffect } from "react";
import { NO_COMMENTS, scopeKey } from "@/features/reviews/domain/reviewComments";
import type { ReviewComment, ReviewLoadState, ReviewScope } from "@/features/reviews/domain/types";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { useReviewsEvents } from "./useReviewsEvents";

/** A scope's comments (listed once, then kept up to date by `review-comments-changed`); none for `null`. */
export function useReviewComments(scope: ReviewScope | null): {
  comments: readonly ReviewComment[];
  loadState: ReviewLoadState | undefined;
} {
  useReviewsEvents(scope !== null);
  const key = scope === null ? null : scopeKey(scope);
  const sessionId = scope?.sessionId ?? null;
  const worktreePath = scope?.worktreePath ?? null;
  useEffect(() => {
    if (sessionId !== null && worktreePath !== null) {
      useReviewsStore.getState().ensureLoaded({ sessionId, worktreePath });
    }
  }, [sessionId, worktreePath]);
  const comments = useReviewsStore((s) => (key === null ? NO_COMMENTS : (s.comments[key] ?? NO_COMMENTS)));
  const loadState = useReviewsStore((s) => (key === null ? undefined : s.loadStates[key]));
  return { comments, loadState };
}
