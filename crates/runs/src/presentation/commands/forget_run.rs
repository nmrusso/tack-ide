use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::forget_run_command::ForgetRunCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Drops an ended run from the list.
#[tauri::command]
pub async fn forget_run(
    runs: State<'_, RunHandlers>,
    command: ForgetRunCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.forget_run.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
