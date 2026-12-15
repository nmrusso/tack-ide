use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::set_ui_language_command::SetUiLanguageCommand;
use crate::application::mappers::ui_language_view::UiLanguageView;
use crate::presentation::commands::settings_command_error::SettingsCommandError;
use crate::wiring::SettingsHandlers;

/// Saves the UI language setting; returns it as saved. Fails with `storageReadOnly` when the
/// database only accepts reads.
#[tauri::command]
pub async fn set_ui_language(
    settings: State<'_, SettingsHandlers>,
    command: SetUiLanguageCommand,
) -> Result<UiLanguageView, SettingsCommandError> {
    let handler = settings.set_ui_language.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SettingsCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
