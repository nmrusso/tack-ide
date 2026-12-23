use files::FileContentView;
use shared::ReportCommandFailure;
use tauri::State;

use crate::application::queries::read_document_query::ReadDocumentQuery;
use crate::presentation::commands::document_command_error::DocumentCommandError;
use crate::wiring::DocumentHandlers;

/// The content of a document of a session, read only: its text, an image as a data URL, or
/// `binary` / `tooLarge`. Refused for a path the session does not have.
#[tauri::command]
pub async fn read_document(
    documents: State<'_, DocumentHandlers>,
    query: ReadDocumentQuery,
) -> Result<FileContentView, DocumentCommandError> {
    let handler = documents.read_document.clone();
    // Asks the database and the disk: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, DocumentCommandError>(handler.handle(&query)?))
        .await
        .report_failure()
}
