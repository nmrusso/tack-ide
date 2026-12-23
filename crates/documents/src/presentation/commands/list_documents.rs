use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::document_view::DocumentView;
use crate::application::queries::list_documents_query::ListDocumentsQuery;
use crate::presentation::commands::document_command_error::DocumentCommandError;
use crate::wiring::DocumentHandlers;

/// The documents of a session (written, named in an answer, printed and clicked), the most recent
/// first.
#[tauri::command]
pub async fn list_documents(
    documents: State<'_, DocumentHandlers>,
    query: ListDocumentsQuery,
) -> Result<Vec<DocumentView>, DocumentCommandError> {
    let handler = documents.list_documents.clone();
    // Asks the database and the disk: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, DocumentCommandError>(handler.handle(&query)?))
        .await
        .report_failure()
}
