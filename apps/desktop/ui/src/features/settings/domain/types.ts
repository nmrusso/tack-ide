import type {
  AppSettingsView_Serialize,
  LanguageServerDefaultView_Serialize,
  SettingsCommandError,
  SettingsSectionView,
  UpdateSettingsCommand_Deserialize,
} from "@/bindings";
import type { LanguagePreference } from "@/shared/i18n";

/** Every app setting as the backend keeps them (General, Terminal, Keyboard overrides, Language servers, Assistant). */
export type AppSettings = AppSettingsView_Serialize;
export type GeneralSettings = AppSettings["general"];
export type TerminalSettings = AppSettings["terminal"];
export type TerminalTheme = TerminalSettings["theme"];
export type LanguageServerCommand = AppSettings["languageServers"][string];
export type LanguageServerDefault = LanguageServerDefaultView_Serialize;
/** A partial change: only what it gives is saved. */
export type SettingsPatch = UpdateSettingsCommand_Deserialize;
/** A Settings page the backend can put back to its defaults. */
export type SettingsSection = SettingsSectionView;

/** Why a settings command failed: the backend's kind, or `unexpected` (IPC broke). */
export type AppSettingsErrorKind = SettingsCommandError["kind"] | "unexpected";

/** A refused change: why, and the setting it broke (`terminal.fontSize`) when the backend names one. */
export interface SettingsFailure {
  kind: AppSettingsErrorKind;
  field: string | null;
}

/**
 * A UI language chosen on this run and not saved (yet): it applies until saved settings arrive.
 * `kind` is why saving failed, `null` while it is being saved.
 */
export interface UnsavedUiLanguage {
  language: LanguagePreference;
  kind: AppSettingsErrorKind | null;
}
