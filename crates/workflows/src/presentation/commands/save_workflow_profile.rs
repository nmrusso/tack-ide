use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::save_workflow_profile_command::SaveWorkflowProfileCommand;
use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// Stores the project's workflow (a preset or a profile) in the app, never in the repository.
#[tauri::command]
pub async fn save_workflow_profile(
    workflows: State<'_, WorkflowHandlers>,
    command: SaveWorkflowProfileCommand,
) -> Result<WorkflowSetupView, WorkflowCommandError> {
    let handler = workflows.save_workflow_profile.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
