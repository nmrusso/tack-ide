use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::export_workflow_to_repo_command::ExportWorkflowToRepoCommand;
use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// Writes the profile in effect to the repository as `.tack/workflow.toml` (never overwrites).
#[tauri::command]
pub async fn export_workflow_to_repo(
    workflows: State<'_, WorkflowHandlers>,
    command: ExportWorkflowToRepoCommand,
) -> Result<WorkflowSetupView, WorkflowCommandError> {
    let handler = workflows.export_workflow_to_repo.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
