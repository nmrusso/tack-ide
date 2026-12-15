/**
 * Public API of the settings feature, for the composition root and other features.
 *
 * - `useAppSettings()`: reads every setting at startup and follows `settings-changed` (mount once).
 * - `useAppSettingsStore`: the settings as the backend keeps them, and their changes (the UI language
 *   among them: `setUiLanguage`); `selectUiLanguage(state)` is the language that applies (`main.tsx`
 *   starts in it).
 * - `SettingsDialog`, `SettingsButton` (the status bar's gear) and `useSettingsDialogStore` (which
 *   page is open; another feature opens a page through it).
 * - `LanguagePicker`: the status bar's interface language picker.
 */
export { useAppSettings } from "./ui/hooks/useAppSettings";
export { selectUiLanguage, useAppSettingsStore } from "./ui/stores/appSettingsStore";
export { useSettingsDialogStore } from "./ui/stores/settingsDialogStore";
export { SettingsDialog } from "./ui/components/SettingsDialog";
export { SettingsButton } from "./ui/components/SettingsButton";
export { LanguagePicker } from "./ui/components/LanguageSelect";
