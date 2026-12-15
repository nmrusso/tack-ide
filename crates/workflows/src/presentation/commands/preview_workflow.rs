use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::workflow_preview_view::WorkflowPreviewView;
use crate::application::queries::preview_workflow_query::PreviewWorkflowQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// What a profile being edited would show in a working tree, without saving it.
#[tauri::command]
pub async fn preview_workflow(
    workflows: State<'_, WorkflowHandlers>,
    query: PreviewWorkflowQuery,
) -> Result<WorkflowPreviewView, WorkflowCommandError> {
    let handler = workflows.preview_workflow.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
