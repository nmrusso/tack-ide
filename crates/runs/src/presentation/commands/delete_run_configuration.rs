use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::delete_run_configuration_command::DeleteRunConfigurationCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Deletes a saved run configuration (a detected one it changed is back).
#[tauri::command]
pub async fn delete_run_configuration(
    runs: State<'_, RunHandlers>,
    command: DeleteRunConfigurationCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.delete_run_configuration.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
