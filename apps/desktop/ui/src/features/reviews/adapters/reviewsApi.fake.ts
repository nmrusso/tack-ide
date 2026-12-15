import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type * as ReviewsApi from "./reviewsApi";

const commentsChanged = fakeEvent<Parameters<Parameters<typeof ReviewsApi.onReviewCommentsChanged>[0]>[0]>();

/**
 * The mock factory for `vi.mock("@/features/reviews/adapters/reviewsApi", …)`: no comments and no news until a test
 * says otherwise; adding, editing, deleting, previewing and sending are bare mocks. Call
 * `resetReviewsApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof ReviewsApi>({
  listReviewComments: () => Promise.resolve([]),
  onReviewCommentsChanged: commentsChanged.listen,
});
export const mockReviewsApi = fake.mock;

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetReviewsApiFake(): void {
  fake.reset();
  commentsChanged.reset();
}
