use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::start_run_command::StartRunCommand;
use crate::application::mappers::run_view::RunView;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Starts a configuration in a worktree for the context's session (or subagent); attach its
/// output with `attach_run_output`. A process that cannot start returns the run `failed`.
#[tauri::command]
pub async fn start_run(
    runs: State<'_, RunHandlers>,
    command: StartRunCommand,
) -> Result<RunView, RunCommandError> {
    let handler = runs.start_run.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
