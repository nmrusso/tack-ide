use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::workflow_setup_view::WorkflowSetupView;
use crate::application::queries::get_workflow_setup_query::GetWorkflowSetupQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// How a project's workflow is set up: where the profile in effect comes from, the profile, the detected convention and the presets.
#[tauri::command]
pub async fn get_workflow_setup(
    workflows: State<'_, WorkflowHandlers>,
    query: GetWorkflowSetupQuery,
) -> Result<WorkflowSetupView, WorkflowCommandError> {
    let handler = workflows.get_workflow_setup.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
