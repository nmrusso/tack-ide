use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::artifact_document_view::ArtifactDocumentView;
use crate::application::queries::read_artifact_document_query::ReadArtifactDocumentQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// The text of a document inside a working tree, to render as Markdown.
#[tauri::command]
pub async fn read_artifact_document(
    workflows: State<'_, WorkflowHandlers>,
    query: ReadArtifactDocumentQuery,
) -> Result<ArtifactDocumentView, WorkflowCommandError> {
    let handler = workflows.read_artifact_document.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
