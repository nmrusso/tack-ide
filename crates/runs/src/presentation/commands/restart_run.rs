use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::restart_run_command::RestartRunCommand;
use crate::application::mappers::run_view::RunView;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Restarts a run in a new terminal (same id and port when free): attach its output again.
#[tauri::command]
pub async fn restart_run(
    runs: State<'_, RunHandlers>,
    command: RestartRunCommand,
) -> Result<RunView, RunCommandError> {
    let handler = runs.restart_run.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
