import { apiFake } from "@/shared/testing/mockApi";
import type { RestorableSession } from "../domain/types";
import type * as RestoreApi from "./restoreApi";

/** What the previous run left open (`listRestorableSessions`). */
let restorable: RestorableSession[] = [];

/** The sessions the previous run left open when the app starts (call before rendering). */
export function seedRestorableSessions(sessions: readonly RestorableSession[]): void {
  restorable = [...sessions];
}

/**
 * The mock factory for `vi.mock("@/features/sessions/adapters/restoreApi", …)`: the seeded sessions to restore
 * (none by default), discarding works; restoring a session is a bare mock. Call
 * `resetRestoreApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof RestoreApi>({
  listRestorableSessions: () => Promise.resolve(structuredClone(restorable)),
  discardRestorableSessions: () => Promise.resolve(),
});
export const mockRestoreApi = fake.mock;

/** Nothing to restore, every call on its fake again (call in `beforeEach`). */
export function resetRestoreApiFake(): void {
  fake.reset();
  restorable = [];
}
