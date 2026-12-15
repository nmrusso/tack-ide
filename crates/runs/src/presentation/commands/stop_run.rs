use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::stop_run_command::StopRunCommand;
use crate::application::mappers::run_view::RunView;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Stops a run (its whole process group).
#[tauri::command]
pub async fn stop_run(
    runs: State<'_, RunHandlers>,
    command: StopRunCommand,
) -> Result<RunView, RunCommandError> {
    let handler = runs.stop_run.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
