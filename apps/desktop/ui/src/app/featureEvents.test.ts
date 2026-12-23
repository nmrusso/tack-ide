import { act, renderHook } from "@testing-library/react";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { resetChangesApiFake, useChangesEvents } from "@/features/changes/testing";
import { resetDocumentsApiFake, useDocumentsEvents } from "@/features/documents/testing";
import { resetFilesApiFake, useFilesEvents } from "@/features/files/testing";
import { resetProjectsApiFake, resetWorktreesApiFake, useProjectsEvents } from "@/features/projects/testing";
import { useReviewsEvents } from "@/features/reviews/testing";
import { resetSessionsApiFake, useSessionsEvents } from "@/features/sessions/testing";
import { useUpdatesEvents } from "@/features/updates";
import { useArtifactsEvents } from "@/features/workflows/testing";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) =>
  (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal),
);
vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => (await import("@/features/files/adapters/filesApi.fake")).mockFilesApi(importOriginal));
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/projects/adapters/worktreesApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/worktreesApi.fake")).mockWorktreesApi(importOriginal),
);
vi.mock("@/features/reviews/adapters/reviewsApi", async (importOriginal) => ({
  ...(await importOriginal<typeof reviewsApi>()),
  onReviewCommentsChanged: vi.fn(),
}));
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);
vi.mock("@/features/updates/adapters/updatesApi", async (importOriginal) => ({
  ...(await importOriginal<typeof updatesApi>()),
  onUpdateAvailable: vi.fn(),
  checkForUpdate: vi.fn(),
}));
vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => ({
  ...(await importOriginal<typeof workflowsApi>()),
  onArtifactsChanged: vi.fn(),
}));

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const documentsApi = await vi.importMock<typeof import("@/features/documents/adapters/documentsApi")>("@/features/documents/adapters/documentsApi");
const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");
const worktreesApi = await vi.importMock<typeof import("@/features/projects/adapters/worktreesApi")>("@/features/projects/adapters/worktreesApi");
const reviewsApi = await vi.importMock<typeof import("@/features/reviews/adapters/reviewsApi")>("@/features/reviews/adapters/reviewsApi");
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");
const updatesApi = await vi.importMock<typeof import("@/features/updates/adapters/updatesApi")>("@/features/updates/adapters/updatesApi");
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");

/** Listens resolve only when the test says so; `active()` counts those listening and not ended. */
const listens = {
  pending: [] as ((stop: () => void) => void)[],
  active: 0,
  listen(): Promise<() => void> {
    return new Promise((resolve) => listens.pending.push(resolve));
  },
  async resolveAll() {
    await act(async () => {
      for (const resolve of listens.pending.splice(0)) {
        listens.active += 1;
        let ended = false;
        resolve(() => {
          if (ended) return;
          ended = true;
          listens.active -= 1;
        });
      }
      await flushPromises();
    });
  },
};

beforeEach(() => {
  resetChangesApiFake();
  resetDocumentsApiFake();
  resetFilesApiFake();
  resetProjectsApiFake();
  resetWorktreesApiFake();
  resetSessionsApiFake();
  listens.pending = [];
  listens.active = 0;
  const listen = () => listens.listen();
  vi.mocked(changesApi.onChangesUpdated).mockImplementation(listen);
  vi.mocked(documentsApi.onDocumentsChanged).mockImplementation(listen);
  vi.mocked(filesApi.onFilesChanged).mockImplementation(listen);
  vi.mocked(filesApi.watchRoot).mockResolvedValue("/work/app");
  vi.mocked(worktreesApi.onProjectWorktreesChanged).mockImplementation(listen);
  vi.mocked(reviewsApi.onReviewCommentsChanged).mockImplementation(listen);
  vi.mocked(sessionsApi.onSessionChanged).mockImplementation(listen);
  vi.mocked(updatesApi.onUpdateAvailable).mockImplementation(listen);
  vi.mocked(updatesApi.checkForUpdate).mockResolvedValue(null);
  vi.mocked(workflowsApi.onArtifactsChanged).mockImplementation(listen);
});

const FEATURE_EVENTS: [string, () => void][] = [
  ["useChangesEvents", useChangesEvents],
  ["useDocumentsEvents", useDocumentsEvents],
  ["useFilesEvents", () => {
    useFilesEvents("/work/app");
  }],
  ["useProjectsEvents", useProjectsEvents],
  ["useReviewsEvents", useReviewsEvents],
  ["useSessionsEvents", useSessionsEvents],
  ["useUpdatesEvents", useUpdatesEvents],
  ["useArtifactsEvents", useArtifactsEvents],
];

describe.each(FEATURE_EVENTS)("%s", (_name, useEvents) => {
  it("listens once while mounted (StrictMode) and stops on unmount", async () => {
    const { unmount } = renderHook(useEvents, { wrapper: StrictMode });
    await listens.resolveAll();
    expect(listens.active).toBe(1);

    unmount();

    expect(listens.active).toBe(0);
  });

  it("stops a listen that resolves after unmount", async () => {
    const { unmount } = renderHook(useEvents, { wrapper: StrictMode });
    unmount();

    await listens.resolveAll();

    expect(listens.active).toBe(0);
  });
});

describe("useSessionsEvents", () => {
  it("lists the open sessions once, after it listens", async () => {
    renderHook(useSessionsEvents, { wrapper: StrictMode });
    expect(sessionsApi.listOpenSessions).not.toHaveBeenCalled();

    await listens.resolveAll();

    expect(sessionsApi.listOpenSessions).toHaveBeenCalledTimes(1);
  });
});

describe("useFilesEvents", () => {
  it("unwatches the root it watched, also when the watch answers after unmount", async () => {
    const { unmount } = renderHook(() => {
      useFilesEvents("/work/app");
    });
    unmount();
    await listens.resolveAll();

    expect(filesApi.unwatchRoot).toHaveBeenCalledWith("/work/app");
  });
});
