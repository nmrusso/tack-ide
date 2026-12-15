use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::artifact_listing_view::ArtifactListingView;
use crate::application::queries::list_artifacts_query::ListArtifactsQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// The profile's artifacts for a session's location, with their files and task progress.
#[tauri::command]
pub async fn list_artifacts(
    workflows: State<'_, WorkflowHandlers>,
    query: ListArtifactsQuery,
) -> Result<ArtifactListingView, WorkflowCommandError> {
    let handler = workflows.list_artifacts.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
