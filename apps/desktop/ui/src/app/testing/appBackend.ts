/**
 * The whole backend faked at the API seam, for tests that render the composition root (`App`): each
 * feature's API module is mocked from its own fake (`<adapter>.fake.ts`), and the bindings answer only
 * `ping`, which never settles. Every fake starts at "nothing to show": no project or session open, nothing to
 * restore, storage ready, settings at their defaults, no provider, no changes, no subagents, nothing
 * pending, an empty catalog, nothing running.
 *
 * Usage, as the test file's FIRST import (its `vi.mock` calls must run before anything loads the API
 * modules):
 *
 *   import { resetAppBackend } from "@/app/testing/appBackend";
 *   beforeEach(resetAppBackend);
 *
 * Tests seed and override through the fakes (`seedOpenProjects`, `vi.mocked(api.x)`, the emitters).
 * Component factories (xterm, diff editor) stay mocked by each test: they are not part of the backend.
 */
import { vi } from "vitest";
import { resetAgentsApiFake } from "@/features/agents/testing";
import { resetChangesApiFake } from "@/features/changes/testing";
import { resetDocumentsApiFake } from "@/features/documents/testing";
import { resetFilesApiFake } from "@/features/files/testing";
import { resetInboxApiFake } from "@/features/inbox/testing";
import { resetProjectsApiFake, resetWorktreesApiFake } from "@/features/projects/testing";
import { resetProvidersApiFake } from "@/features/providers/testing";
import { resetFakeRuns } from "@/features/runs/testing";
import { resetSessionSetsApiFake } from "@/features/session-sets/testing";
import { resetSessionStatusApiFake } from "@/features/session-status/testing";
import { resetRestoreApiFake, resetSessionsApiFake } from "@/features/sessions/testing";
import { resetSettingsApiFake } from "@/features/settings/testing";
import { resetStores } from "@/shared/testing/resetStores";
import { resetStorageApiFake } from "@/features/storage/testing";
import { resetTerminalsApiFake } from "@/features/terminals/testing";

vi.mock("@/bindings", () => ({ commands: { ping: () => new Promise<string>(() => undefined) } }));
vi.mock("@/features/agents/adapters/agentsApi", async (importOriginal) => (await import("@/features/agents/adapters/agentsApi.fake")).mockAgentsApi(importOriginal));
vi.mock("@/features/catalog/adapters/catalogApi", async (importOriginal) =>
  (await import("@/features/catalog/adapters/catalogApi.fake")).mockCatalogApi(importOriginal),
);
vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) =>
  (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal),
);
vi.mock("@/features/documents/adapters/thumbnail", async () => (await import("@/features/documents/adapters/thumbnail.fake")).mockThumbnail());
vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => (await import("@/features/files/adapters/filesApi.fake")).mockFilesApi(importOriginal));
vi.mock("@/features/inbox/adapters/inboxApi", async (importOriginal) => (await import("@/features/inbox/adapters/inboxApi.fake")).mockInboxApi(importOriginal));
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/projects/adapters/worktreesApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/worktreesApi.fake")).mockWorktreesApi(importOriginal),
);
vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) =>
  (await import("@/features/providers/adapters/providersApi.fake")).mockProvidersApi(importOriginal),
);
vi.mock("@/features/pulls/adapters/pullsApi", async (importOriginal) => (await import("@/features/pulls/adapters/pullsApi.fake")).mockPullsApi(importOriginal));
vi.mock("@/features/resources/adapters/resourcesApi", async () => (await import("@/features/resources/adapters/resourcesApi.fake")).mockResourcesApi());
vi.mock("@/features/runs/adapters/runsApi", async (importOriginal) => (await import("@/features/runs/adapters/runsApi.fake")).mockRunsApi(importOriginal));
vi.mock("@/features/sessions/adapters/restoreApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/restoreApi.fake")).mockRestoreApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);
vi.mock("@/features/session-sets/adapters/sessionSetsApi", async () => (await import("@/features/session-sets/adapters/sessionSetsApi.fake")).mockSessionSetsApi());
vi.mock("@/features/session-status/adapters/sessionStatusApi", async (importOriginal) =>
  (await import("@/features/session-status/adapters/sessionStatusApi.fake")).mockSessionStatusApi(importOriginal),
);
vi.mock("@/features/settings/adapters/settingsApi", async (importOriginal) =>
  (await import("@/features/settings/adapters/settingsApi.fake")).mockSettingsApi(importOriginal),
);
vi.mock("@/features/storage/adapters/storageApi", async (importOriginal) =>
  (await import("@/features/storage/adapters/storageApi.fake")).mockStorageApi(importOriginal),
);
vi.mock("@/features/terminals/adapters/terminalsApi", async (importOriginal) =>
  (await import("@/features/terminals/adapters/terminalsApi.fake")).mockTerminalsApi(importOriginal),
);
vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) =>
  (await import("@/features/workflows/adapters/workflowsApi.fake")).mockWorkflowsApi(importOriginal),
);

/** Every fake back to "nothing to show" and every store to its initial state (call in `beforeEach`). */
export function resetAppBackend(): void {
  localStorage.clear();
  resetStores();
  for (const reset of [
    resetAgentsApiFake,
    resetChangesApiFake,
    resetDocumentsApiFake,
    resetFilesApiFake,
    resetInboxApiFake,
    resetProjectsApiFake,
    resetWorktreesApiFake,
    resetProvidersApiFake,
    resetFakeRuns,
    resetSessionsApiFake,
    resetRestoreApiFake,
    resetSessionSetsApiFake,
    resetSessionStatusApiFake,
    resetSettingsApiFake,
    resetStorageApiFake,
    resetTerminalsApiFake,
  ]) {
    reset();
  }
}
