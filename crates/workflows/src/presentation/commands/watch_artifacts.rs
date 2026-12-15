use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::watch_artifacts_command::WatchArtifactsCommand;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// Follows a working tree's artifacts: changes arrive as the `artifactsChangedEvent` event.
#[tauri::command]
pub async fn watch_artifacts(
    workflows: State<'_, WorkflowHandlers>,
    command: WatchArtifactsCommand,
) -> Result<(), WorkflowCommandError> {
    let handler = workflows.watch_artifacts.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
