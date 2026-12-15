use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::workflow_features_view::WorkflowFeaturesView;
use crate::application::queries::list_workflow_features_query::ListWorkflowFeaturesQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// The feature folders of the profile in effect at a working tree and the one in use.
#[tauri::command]
pub async fn list_workflow_features(
    workflows: State<'_, WorkflowHandlers>,
    query: ListWorkflowFeaturesQuery,
) -> Result<WorkflowFeaturesView, WorkflowCommandError> {
    let handler = workflows.list_workflow_features.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
