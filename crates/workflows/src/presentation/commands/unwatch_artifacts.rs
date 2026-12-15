use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::unwatch_artifacts_command::UnwatchArtifactsCommand;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// Stops following a working tree's artifacts.
#[tauri::command]
pub async fn unwatch_artifacts(
    workflows: State<'_, WorkflowHandlers>,
    command: UnwatchArtifactsCommand,
) -> Result<(), WorkflowCommandError> {
    let handler = workflows.unwatch_artifacts.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
