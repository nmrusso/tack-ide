import { onReviewCommentsChanged } from "@/features/reviews/adapters/reviewsApi";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { useSharedSubscription } from "@/shared/hooks/useSubscription";
import { sharedSubscription } from "@/shared/lib/subscription";

/** One backend subscription shared by every mounted view of the comments (the review bar, the diff). */
const reviewCommentsChanged = sharedSubscription(
  () =>
    onReviewCommentsChanged((event) => {
      useReviewsStore.getState().handleChanged(event);
    }),
  "review-comments-changed",
);

/**
 * Routes `review-comments-changed` to the reviews store while mounted and `enabled` (some comments
 * are shown): they are listed again.
 */
export function useReviewsEvents(enabled = true): void {
  useSharedSubscription(reviewCommentsChanged, enabled);
}
