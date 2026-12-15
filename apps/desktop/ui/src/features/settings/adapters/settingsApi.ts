import { commands, events, type SettingsCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { AppSettings, LanguageServerDefault, SettingsPatch, SettingsSection } from "../domain/types";

/** Whether a rejection is the backend's `SettingsCommandError` (`{ kind, message }`). */
export const isSettingsCommandError = isCommandError<SettingsCommandError["kind"]>({
  storageReadOnly: true,
  storage: true,
  invalidValue: true,
  internal: true,
  invalidInput: true,
});

/**
 * The setting an `invalidInput` rejection names (`terminal.fontSize`, `keybindings.palette.open`),
 * read from its message (`` `terminal.fontSize` is invalid: … ``); `null` when it names none.
 */
export function invalidField(error: SettingsCommandError): string | null {
  if (error.kind !== "invalidInput") return null;
  return /^`([^`]+)`/.exec(error.message)?.[1] ?? null;
}

/** Every app setting (General, Terminal, Keyboard overrides, Language servers). */
export function getSettings(): Promise<AppSettings> {
  return commands.getSettings();
}

/**
 * Changes only what `patch` gives, all or nothing; resolves to every setting as saved. Rejects with
 * a `SettingsCommandError` (`invalidInput` naming the field: see `invalidField`).
 */
export function updateSettings(patch: SettingsPatch): Promise<AppSettings> {
  return commands.updateSettings(patch);
}

/** Puts one Settings page back to its defaults; resolves to every setting as saved. */
export function resetSettings(section: SettingsSection): Promise<AppSettings> {
  return commands.resetSettings({ section });
}

/** The built-in language → server table, by language id. */
export function languageServerDefaults(): Promise<Partial<Record<string, LanguageServerDefault>>> {
  return commands.languageServerDefaults();
}

/** Calls `listener` with every setting each time they change (`settings-changed`). Resolves to the unlisten function. */
export function onSettingsChanged(listener: (settings: AppSettings) => void): Promise<() => void> {
  return events.settingsChanged.listen((event) => {
    listener(event.payload.settings);
  });
}
