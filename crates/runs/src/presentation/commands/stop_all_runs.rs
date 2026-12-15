use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::stop_all_runs_command::StopAllRunsCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Stops every live run (of one project, when given); how many.
#[tauri::command]
pub async fn stop_all_runs(
    runs: State<'_, RunHandlers>,
    command: StopAllRunsCommand,
) -> Result<u32, RunCommandError> {
    let handler = runs.stop_all_runs.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
