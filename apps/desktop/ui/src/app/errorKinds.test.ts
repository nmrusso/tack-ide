import { describe, expect, it, vi } from "vitest";
import { i18n } from "@/shared/i18n";

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const { isCatalogCommandError } = await vi.importActual<typeof import("@/features/catalog/adapters/catalogApi")>(
  "@/features/catalog/adapters/catalogApi",
);
const { isChangesCommandError } = await vi.importActual<typeof import("@/features/changes/adapters/changesApi")>(
  "@/features/changes/adapters/changesApi",
);
const { isDocumentCommandError } = await vi.importActual<typeof import("@/features/documents/adapters/documentsApi")>(
  "@/features/documents/adapters/documentsApi",
);
const { isFilesCommandError } = await vi.importActual<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");
const { isLanguageCommandError } = await vi.importActual<typeof import("@/features/language/adapters/languageApi")>(
  "@/features/language/adapters/languageApi",
);
const { isProjectCommandError } = await vi.importActual<typeof import("@/features/projects/adapters/projectsApi")>(
  "@/features/projects/adapters/projectsApi",
);
const { isSessionCommandError } = await vi.importActual<typeof import("@/features/sessions/adapters/sessionsApi")>(
  "@/features/sessions/adapters/sessionsApi",
);
const { isSettingsCommandError } = await vi.importActual<typeof import("@/features/settings/adapters/settingsApi")>(
  "@/features/settings/adapters/settingsApi",
);
const { isWorkflowCommandError } = await vi.importActual<typeof import("@/features/workflows/adapters/workflowsApi")>(
  "@/features/workflows/adapters/workflowsApi",
);

/** Error kinds the backend added in its second wiring phase, and where the UI words them. */
const cases = [
  ["files", "unknownRoot", isFilesCommandError, "files.errors.unknownRoot"],
  ["changes", "unknownRoot", isChangesCommandError, "changes.errors.unknownRoot"],
  ["workflows", "unknownRoot", isWorkflowCommandError, "workflows.errors.unknownRoot"],
  // The editor logs language errors (no per-kind message).
  ["language", "unknownRoot", isLanguageCommandError, null],
  ["projects", "internal", isProjectCommandError, "projects.errors.internal"],
  ["settings", "internal", isSettingsCommandError, "settings.errors.internal"],
  // M8: Settings name the field a change broke.
  ["settings", "invalidInput", isSettingsCommandError, "settings.errors.invalidInput"],
  // M13: typing into a session that cannot take text, and the catalog's own kinds.
  ["sessions", "inputRefused", isSessionCommandError, "sessions.errors.inputRefused"],
  ["sessions", "reservedLaunchArgument", isSessionCommandError, "sessions.errors.reservedLaunchArgument"],
  ["catalog", "notListed", isCatalogCommandError, "catalog.errors.notListed"],
  ["catalog", "tooLarge", isCatalogCommandError, "catalog.errors.tooLarge"],
  // A blocking task that broke on the backend (`command_error!`).
  ["catalog", "internal", isCatalogCommandError, "catalog.errors.internal"],
  ["workflows", "internal", isWorkflowCommandError, "workflows.errors.internal"],
  ["files", "internal", isFilesCommandError, "files.errors.internal"],
  ["language", "internal", isLanguageCommandError, null],
  // A session's documents.
  ["documents", "notRecorded", isDocumentCommandError, "documents.errors.notRecorded"],
  ["documents", "executable", isDocumentCommandError, "documents.errors.executable"],
] as const;

describe("new backend error kinds", () => {
  it.each(cases)("%s recognizes `%s` and words it in English and Spanish", async (_module, kind, isError, key) => {
    expect(isError({ kind, message: "raw" })).toBe(true);
    if (key === null) return;

    const english = i18n.t(key);
    await i18n.changeLanguage("es");
    const spanish = i18n.t(key);

    expect(english).not.toBe(key);
    expect(spanish).not.toBe(key);
    expect(spanish).not.toBe(english);
  });
});
