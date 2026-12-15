use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::set_workflow_off_command::SetWorkflowOffCommand;
use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// Turns the project's workflow off, or back to the detected convention.
#[tauri::command]
pub async fn set_workflow_off(
    workflows: State<'_, WorkflowHandlers>,
    command: SetWorkflowOffCommand,
) -> Result<WorkflowSetupView, WorkflowCommandError> {
    let handler = workflows.set_workflow_off.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
