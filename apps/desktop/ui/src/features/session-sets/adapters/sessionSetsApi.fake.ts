import { act } from "@testing-library/react";
import { vi } from "vitest";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import type * as SessionSetsApi from "./sessionSetsApi";

/** `session-sets-changed`, fired by `emitSessionSetsChanged`. */
const setsChanged = fakeEvent<string>();

/** The backend says a project's saved sets changed, inside `act`. */
export function emitSessionSetsChanged(projectId: string): void {
  act(() => {
    setsChanged.emit(projectId);
  });
}

/**
 * The mock factory for `vi.mock("@/features/session-sets/adapters/sessionSetsApi", …)`: no saved sets and no
 * news until a test says otherwise (`emitSessionSetsChanged`); saving, renaming, deleting and
 * restoring are bare mocks.
 */
export function mockSessionSetsApi(): typeof SessionSetsApi {
  return {
    listSessionSets: vi.fn(() => Promise.resolve([])),
    saveSessionSet: vi.fn(),
    saveSessionForLater: vi.fn(),
    updateSessionSet: vi.fn(),
    renameSessionSet: vi.fn(),
    deleteSessionSet: vi.fn(),
    restoreSessionSet: vi.fn(),
    onSessionSetsChanged: vi.fn(setsChanged.listen),
  };
}

/** No listener left (call in `beforeEach`). */
export function resetSessionSetsApiFake(): void {
  setsChanged.reset();
}
