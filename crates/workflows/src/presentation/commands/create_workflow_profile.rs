use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::create_workflow_profile_command::CreateWorkflowProfileCommand;
use crate::application::mappers::workflow_profile_view::WorkflowProfileView;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// Gives the project the bundled SDD profile; never replaces an existing one.
#[tauri::command]
pub async fn create_workflow_profile(
    workflows: State<'_, WorkflowHandlers>,
    command: CreateWorkflowProfileCommand,
) -> Result<WorkflowProfileView, WorkflowCommandError> {
    let handler = workflows.create_workflow_profile.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
