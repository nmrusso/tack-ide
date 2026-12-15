use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::update_settings_command::UpdateSettingsCommand;
use crate::application::mappers::app_settings_view::AppSettingsView;
use crate::presentation::commands::settings_command_error::SettingsCommandError;
use crate::wiring::SettingsHandlers;

/// Changes the settings given (only those), all or nothing; returns every setting as saved.
/// Fails with `invalidInput` (naming the field) when a change breaks a rule, `storageReadOnly`
/// when the database only accepts reads. Every change is announced as `settings-changed`.
#[tauri::command]
pub async fn update_settings(
    settings: State<'_, SettingsHandlers>,
    command: UpdateSettingsCommand,
) -> Result<AppSettingsView, SettingsCommandError> {
    let handler = settings.update_settings.clone();
    // It may read files or the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SettingsCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
