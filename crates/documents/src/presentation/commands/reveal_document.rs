use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::reveal_document_command::RevealDocumentCommand;
use crate::presentation::commands::document_command_error::DocumentCommandError;
use crate::wiring::DocumentHandlers;

/// Shows a document of a session in the system's file manager.
#[tauri::command]
pub async fn reveal_document(
    documents: State<'_, DocumentHandlers>,
    command: RevealDocumentCommand,
) -> Result<(), DocumentCommandError> {
    let handler = documents.reveal_document.clone();
    // Asks the database and the disk: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, DocumentCommandError>(handler.handle(&command)?))
        .await
        .report_failure()
}
