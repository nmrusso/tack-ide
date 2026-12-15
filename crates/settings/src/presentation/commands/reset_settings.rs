use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::reset_settings_command::ResetSettingsCommand;
use crate::application::mappers::app_settings_view::AppSettingsView;
use crate::presentation::commands::settings_command_error::SettingsCommandError;
use crate::wiring::SettingsHandlers;

/// Puts one Settings page back to its defaults; returns every setting as saved.
#[tauri::command]
pub async fn reset_settings(
    settings: State<'_, SettingsHandlers>,
    command: ResetSettingsCommand,
) -> Result<AppSettingsView, SettingsCommandError> {
    let handler = settings.reset_settings.clone();
    // It may read files or the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SettingsCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
