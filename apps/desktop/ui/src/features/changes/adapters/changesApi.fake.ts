import { act } from "@testing-library/react";
import type { ChangesUpdatedEvent } from "@/bindings";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import { changeSet, pushedChanges } from "../domain/changes.fixtures";
import type * as ChangesApi from "./changesApi";

const changesUpdated = fakeEvent<ChangesUpdatedEvent>();

/**
 * The mock factory for `vi.mock("@/features/changes/adapters/changesApi", …)`: a clean working tree at each root,
 * nothing pushed that is not here, every file at a revision reads `x`, no update until `emitChangesUpdated`; the rest are bare mocks.
 * Call `resetChangesApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof ChangesApi>({
  listChanges: (root) => Promise.resolve(changeSet({ root })),
  listPushedChanges: ({ directory }) => Promise.resolve(pushedChanges({ root: directory })),
  readFileAtRevision: () => Promise.resolve({ kind: "text", text: "x" }),
  onChangesUpdated: changesUpdated.listen,
});
export const mockChangesApi = fake.mock;

/** The backend reports a root's changes moved, inside `act`. */
export function emitChangesUpdated(payload: ChangesUpdatedEvent): void {
  act(() => {
    changesUpdated.emit(payload);
  });
}

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetChangesApiFake(): void {
  fake.reset();
  changesUpdated.reset();
}
