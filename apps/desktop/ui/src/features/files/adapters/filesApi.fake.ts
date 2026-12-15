import { act } from "@testing-library/react";
import type { FilesChangedEvent } from "@/bindings";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type * as FilesApi from "./filesApi";

const filesChanged = fakeEvent<FilesChangedEvent>();

/**
 * The mock factory for `vi.mock("@/features/files/adapters/filesApi", …)`: every folder is empty, no file matches a
 * search, watching a root works, nothing changes until `emitFilesChanged`; reading, writing and the
 * file operations are bare mocks. Call `resetFilesApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof FilesApi>({
  listDirectory: () => Promise.resolve([]),
  findFiles: () => Promise.resolve([]),
  watchRoot: (root) => Promise.resolve(root),
  unwatchRoot: () => Promise.resolve(),
  onFilesChanged: filesChanged.listen,
});
export const mockFilesApi = fake.mock;

/** The backend reports files changed under a watched root, inside `act`. */
export function emitFilesChanged(payload: FilesChangedEvent): void {
  act(() => {
    filesChanged.emit(payload);
  });
}

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetFilesApiFake(): void {
  fake.reset();
  filesChanged.reset();
}
