import { act } from "@testing-library/react";
import type { ProjectView } from "@/bindings";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type { ProjectTrustChange } from "@/features/projects/domain/types";
import type * as ProjectsApi from "./projectsApi";

const trustChanged = fakeEvent<ProjectTrustChange>();

/** What the fake backend has open (`listOpenProjects`). */
let open: ProjectView[] = [];

/** The projects the backend has open when the app starts (call before rendering). */
export function seedOpenProjects(projects: readonly ProjectView[]): void {
  open = [...projects];
}

/**
 * The mock factory for `vi.mock("@/features/projects/adapters/projectsApi", …)`: the open projects are the seeded
 * ones, no recent projects, closing works, every folder is trusted and that changes only with
 * `emitProjectTrustChanged`; picking a folder, opening, saving settings and trusting are bare mocks. Call `resetProjectsApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof ProjectsApi>({
  listOpenProjects: () => Promise.resolve(structuredClone(open)),
  listRecentProjects: () => Promise.resolve([]),
  closeProject: () => Promise.resolve(),
  getFolderTrust: () => Promise.resolve({ trusted: true, projectId: null }),
  onProjectTrustChanged: trustChanged.listen,
});
export const mockProjectsApi = fake.mock;

/** The backend reports a project was trusted or is not any more, inside `act`. */
export function emitProjectTrustChanged(payload: ProjectTrustChange): void {
  act(() => {
    trustChanged.emit(payload);
  });
}

/** Nothing open, every call on its fake again, no listener (call in `beforeEach`). */
export function resetProjectsApiFake(): void {
  fake.reset();
  trustChanged.reset();
  open = [];
}
