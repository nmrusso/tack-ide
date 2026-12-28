import { act } from "@testing-library/react";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type { DocumentsChange } from "../domain/types";
import type * as DocumentsApi from "./documentsApi";

const documentsChanged = fakeEvent<DocumentsChange>();

/**
 * The mock factory for `vi.mock("@/features/documents/adapters/documentsApi", …)`: no session has
 * documents, no printed path is an image, the home folder is `/home/dev`, the system opens and shows
 * anything, nothing changes until `emitDocumentsChanged`; reading and recording are bare mocks. Call
 * `resetDocumentsApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof DocumentsApi>({
  listDocuments: () => Promise.resolve([]),
  previewPrintedImage: () => Promise.resolve(null),
  openWithSystem: () => Promise.resolve(),
  revealDocument: () => Promise.resolve(),
  onDocumentsChanged: documentsChanged.listen,
  homeFolder: () => Promise.resolve("/home/dev"),
});
export const mockDocumentsApi = fake.mock;

/** The backend reports a session's documents changed, inside `act`. */
export function emitDocumentsChanged(payload: DocumentsChange): void {
  act(() => {
    documentsChanged.emit(payload);
  });
}

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetDocumentsApiFake(): void {
  fake.reset();
  documentsChanged.reset();
}
