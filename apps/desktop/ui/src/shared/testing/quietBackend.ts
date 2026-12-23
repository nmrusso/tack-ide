import type { AppSettingsView_Serialize } from "@/bindings";

/**
 * A `@/bindings` mock for tests that render the whole `App` but are about one module: every command
 * the app calls on its own at startup answers "nothing to show" (storage ready, no sessions to
 * restore, no saved session sets, no recent projects, no worktrees, the default language and settings, no subagents, no documents, no review comments, empty folders, no git status, no update, no pull request, nothing pending in the inbox, an empty catalog, resources watched but never sampled, nothing running), every typed event can be
 * listened to and never fires, and `ping` never settles. Tests mock the API module they are about on
 * top of this. The saved settings come from the caller (`shared` knows no feature): the settings
 * feature's defaults fixture, answered as a fresh copy on every read.
 *
 * Usage:
 *
 *   vi.mock("@/bindings", async () =>
 *     (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
 *   );
 */
export function quietBindings(settings: AppSettingsView_Serialize) {
  const silentEvent = { listen: () => Promise.resolve(() => undefined) };
  return {
    commands: {
      ping: () => new Promise<string>(() => undefined),
      getStorageStatus: () =>
        Promise.resolve({ kind: "ready", schemaVersion: "1", migratedFrom: null, backupPath: null }),
      listRestorableSessions: () => Promise.resolve([]),
      listSessionSets: () => Promise.resolve([]),
      listRecentProjects: () => Promise.resolve([]),
      listProjectWorktrees: () => Promise.resolve([]),
      getSettings: () => Promise.resolve(structuredClone(settings)),
      setActiveSession: () => Promise.resolve(null),
      setNotificationTexts: () => Promise.resolve(null),
      nextWaitingSession: () => Promise.resolve(null),
      listSessionAgents: () => Promise.resolve([]),
      listDocuments: () => Promise.resolve([]),
      listReviewComments: () => Promise.resolve([]),
      listPendingRequests: () => Promise.resolve([]),
      listDirectory: () => Promise.resolve([]),
      findFiles: () => Promise.resolve([]),
      watchRoot: (command: { root: string }) => Promise.resolve(command.root),
      unwatchRoot: () => Promise.resolve(null),
      worktreeFileStatus: () => Promise.reject(new Error("not a git repository")),
      checkForUpdate: () => Promise.resolve(null),
      pullRequestFor: () => Promise.resolve(null),
      listCatalog: () => Promise.resolve([]),
      watchCatalog: () => Promise.resolve(null),
      unwatchCatalog: () => Promise.resolve(null),
      watchResourceUsage: () => Promise.resolve(null),
      unwatchResourceUsage: () => Promise.resolve(null),
      listRuns: () => Promise.resolve([]),
      listProviderModels: () => Promise.resolve([]),
      listRunConfigurations: () => Promise.resolve([]),
      suspendPreviews: () => Promise.resolve(null),
    },
    events: new Proxy({}, { get: () => silentEvent }),
  };
}
