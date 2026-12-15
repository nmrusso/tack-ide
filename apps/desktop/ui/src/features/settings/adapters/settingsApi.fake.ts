import { vi } from "vitest";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { resetMocks } from "@/shared/testing/mockApi";
import { appSettings, LANGUAGE_DEFAULTS } from "../domain/appSettings.fixtures";
import type { AppSettings, SettingsPatch, SettingsSection } from "../domain/types";
import type * as SettingsApi from "./settingsApi";

/** `settings-changed`, as the fake delivers it. */
const settingsChanged = fakeEvent<AppSettings>();

/** The module `mockSettingsApi` made (one per test file). */
let made: typeof SettingsApi | null = null;

/** What the fake backend has saved now. */
let saved: AppSettings = appSettings();

/** Fires `settings-changed` to whoever listens through the fake. */
export function emitSettingsChanged(settings: AppSettings): void {
  saved = settings;
  settingsChanged.emit(settings);
}

/** What the fake backend has saved, as if a previous run had (call before rendering). */
export function seedSettings(settings: AppSettings): void {
  saved = settings;
}

function without<T>(record: Readonly<Partial<Record<string, T>>>, ids: readonly string[] = []): Partial<Record<string, T>> {
  return Object.fromEntries(Object.entries(record).filter(([id]) => !ids.includes(id)));
}

/** `patch` applied the way the backend does (only what it gives; keybindings: replaceAll, reset, set). */
function patched(settings: AppSettings, patch: SettingsPatch): AppSettings {
  const keys = patch.keybindings;
  const servers = patch.languageServers;
  const keybindings = keys
    ? { ...without(keys.replaceAll ? {} : settings.keybindings, keys.reset), ...(keys.set ?? {}) }
    : settings.keybindings;
  const languageServers = servers
    ? { ...without(settings.languageServers, servers.reset ?? []), ...(servers.set ?? {}) }
    : settings.languageServers;
  return {
    general: { ...settings.general, ...(patch.general as Partial<AppSettings["general"]>) },
    terminal: { ...settings.terminal, ...(patch.terminal as Partial<AppSettings["terminal"]>) },
    keybindings: keybindings as AppSettings["keybindings"],
    languageServers: languageServers as AppSettings["languageServers"],
    assistant: { ...settings.assistant, ...assistantPatch(patch.assistant) },
  };
}

/** An Assistant patch as saved: `""` puts a model back to the CLI's default, a field left out stays. */
function assistantPatch(patch: SettingsPatch["assistant"]): Partial<AppSettings["assistant"]> {
  if (!patch) return {};
  const saved: Partial<AppSettings["assistant"]> = {};
  if (patch.provider) saved.provider = patch.provider;
  if (typeof patch.loadProjectContext === "boolean") saved.loadProjectContext = patch.loadProjectContext;
  if (typeof patch.timeoutSecs === "number") saved.timeoutSecs = patch.timeoutSecs;
  if (typeof patch.claudeModel === "string") saved.claudeModel = patch.claudeModel === "" ? null : patch.claudeModel;
  if (typeof patch.codexModel === "string") saved.codexModel = patch.codexModel === "" ? null : patch.codexModel;
  return saved;
}

const SECTION_KEYS = {
  general: "general",
  terminal: "terminal",
  keyboard: "keybindings",
  languageServers: "languageServers",
  assistant: "assistant",
} as const satisfies Record<SettingsSection, keyof AppSettings>;

/**
 * A settings API for tests that render the app: a backend that saves what it is asked (starting at
 * the defaults, or what `seedSettings` gave), no other window. Each
 * function is a `vi.fn`, so tests can override it; `resetSettingsApiFake` puts them back.
 */
export async function mockSettingsApi(importOriginal: <T>() => Promise<T>): Promise<typeof SettingsApi> {
  const actual = await importOriginal<typeof SettingsApi>();
  made = {
    isSettingsCommandError: actual.isSettingsCommandError,
    invalidField: actual.invalidField,
    getSettings: vi.fn(() => Promise.resolve(saved)),
    updateSettings: vi.fn((patch: SettingsPatch) => {
      saved = patched(saved, patch);
      return Promise.resolve(saved);
    }),
    resetSettings: vi.fn((section: SettingsSection) => {
      const key = SECTION_KEYS[section];
      saved = { ...saved, [key]: appSettings()[key] };
      return Promise.resolve(saved);
    }),
    languageServerDefaults: vi.fn(() => Promise.resolve(LANGUAGE_DEFAULTS)),
    onSettingsChanged: vi.fn(settingsChanged.listen),
  };
  return made;
}

/** Back to a backend at the defaults, every function on the fake's behavior (call in `beforeEach`). */
export function resetSettingsApiFake(): void {
  resetMocks(made);
  settingsChanged.reset();
  saved = appSettings();
}
