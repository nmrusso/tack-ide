use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::save_run_configuration_command::SaveRunConfigurationCommand;
use crate::application::mappers::run_configuration_view::RunConfigurationView;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Saves a run configuration (new, or a change of a detected or saved one).
#[tauri::command]
pub async fn save_run_configuration(
    runs: State<'_, RunHandlers>,
    command: SaveRunConfigurationCommand,
) -> Result<RunConfigurationView, RunCommandError> {
    let handler = runs.save_run_configuration.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
