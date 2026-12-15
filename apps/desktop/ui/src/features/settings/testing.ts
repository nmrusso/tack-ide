/** Test entry of the settings feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { emitSettingsChanged, mockSettingsApi, resetSettingsApiFake, seedSettings } from "./adapters/settingsApi.fake";
export { appSettings, appSettingsIn } from "./domain/appSettings.fixtures";
