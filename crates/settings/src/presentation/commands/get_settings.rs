use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::app_settings_view::AppSettingsView;
use crate::application::queries::get_settings_query::GetSettingsQuery;
use crate::presentation::commands::settings_command_error::SettingsCommandError;
use crate::wiring::SettingsHandlers;

/// Every app setting (General, Terminal, Keyboard overrides, Language servers).
#[tauri::command]
pub async fn get_settings(
    settings: State<'_, SettingsHandlers>,
) -> Result<AppSettingsView, SettingsCommandError> {
    let handler = settings.get_settings.clone();
    // The first read loads the database: off the async workers.
    shared::run_blocking(move || {
        Ok::<_, SettingsCommandError>(handler.handle(GetSettingsQuery {})?)
    })
    .await
    .report_failure()
}
