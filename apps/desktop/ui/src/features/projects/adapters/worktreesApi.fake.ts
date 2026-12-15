import { act } from "@testing-library/react";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type { ProjectWorktreesChange } from "@/features/projects/domain/types";
import type * as WorktreesApi from "./worktreesApi";

const worktreesChanged = fakeEvent<ProjectWorktreesChange>();

/**
 * The mock factory for `vi.mock("@/features/projects/adapters/worktreesApi", …)`: no project has worktrees and
 * nothing changes until `emitWorktreesChanged`. Call `resetWorktreesApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof WorktreesApi>({
  listProjectWorktrees: () => Promise.resolve([]),
  onProjectWorktreesChanged: worktreesChanged.listen,
});
export const mockWorktreesApi = fake.mock;

/** The backend reports a project's worktrees changed, inside `act`. */
export function emitWorktreesChanged(payload: ProjectWorktreesChange): void {
  act(() => {
    worktreesChanged.emit(payload);
  });
}

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetWorktreesApiFake(): void {
  fake.reset();
  worktreesChanged.reset();
}
