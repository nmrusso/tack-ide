use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::record_printed_path_command::RecordPrintedPathCommand;
use crate::application::mappers::document_view::DocumentView;
use crate::presentation::commands::document_command_error::DocumentCommandError;
use crate::wiring::DocumentHandlers;

/// The user clicked a path in the terminal of a session: records it and answers what it is.
#[tauri::command]
pub async fn record_printed_path(
    documents: State<'_, DocumentHandlers>,
    command: RecordPrintedPathCommand,
) -> Result<DocumentView, DocumentCommandError> {
    let handler = documents.record_printed_path.clone();
    // Asks the database and the disk: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, DocumentCommandError>(handler.handle(&command)?))
        .await
        .report_failure()
}
