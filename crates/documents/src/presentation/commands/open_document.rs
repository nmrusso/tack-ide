use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::open_document_command::OpenDocumentCommand;
use crate::presentation::commands::document_command_error::DocumentCommandError;
use crate::wiring::DocumentHandlers;

/// Opens a document of a session with the system's program for it; never something that would run.
#[tauri::command]
pub async fn open_document(
    documents: State<'_, DocumentHandlers>,
    command: OpenDocumentCommand,
) -> Result<(), DocumentCommandError> {
    let handler = documents.open_document.clone();
    // Asks the database and the disk: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, DocumentCommandError>(handler.handle(&command)?))
        .await
        .report_failure()
}
