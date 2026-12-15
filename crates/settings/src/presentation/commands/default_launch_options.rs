use providers::LaunchOptionsView;
use shared::ReportCommandFailure;
use tauri::State;

use crate::application::queries::default_launch_options_query::DefaultLaunchOptionsQuery;
use crate::presentation::commands::settings_command_error::SettingsCommandError;
use crate::wiring::SettingsHandlers;

/// The launch options a new session of `provider` in the project starts from: the last ones
/// used there, else the provider's defaults.
#[tauri::command]
pub async fn default_launch_options(
    settings: State<'_, SettingsHandlers>,
    query: DefaultLaunchOptionsQuery,
) -> Result<LaunchOptionsView, SettingsCommandError> {
    let handler = settings.default_launch_options.clone();
    // It reads the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SettingsCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
