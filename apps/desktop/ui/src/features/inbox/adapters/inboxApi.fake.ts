import { act } from "@testing-library/react";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type * as InboxApi from "./inboxApi";
import type { PendingRequestsChange } from "../domain/types";

const requestsChanged = fakeEvent<PendingRequestsChange>();

/**
 * The mock factory for `vi.mock("@/features/inbox/adapters/inboxApi", …)`: nothing pending and
 * nothing new until `emitPendingRequestsChanged`; answering is a bare mock. Call
 * `resetInboxApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof InboxApi>({
  listPendingRequests: () => Promise.resolve([]),
  onPendingRequestsChanged: requestsChanged.listen,
});
export const mockInboxApi = fake.mock;

/** The backend reports the pending requests changed, inside `act`. */
export function emitPendingRequestsChanged(payload: PendingRequestsChange): void {
  act(() => {
    requestsChanged.emit(payload);
  });
}

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetInboxApiFake(): void {
  fake.reset();
  requestsChanged.reset();
}
