use shared::ReportCommandFailure;
use tauri::State;

use crate::application::queries::preview_printed_image_query::PreviewPrintedImageQuery;
use crate::presentation::commands::document_command_error::DocumentCommandError;
use crate::wiring::DocumentHandlers;

/// The mouse rests on a path in the terminal of a session: the image there as a data URL, `null`
/// when there is no picture to show. The session gets no access to the file.
#[tauri::command]
pub async fn preview_printed_image(
    documents: State<'_, DocumentHandlers>,
    query: PreviewPrintedImageQuery,
) -> Result<Option<String>, DocumentCommandError> {
    let handler = documents.preview_printed_image.clone();
    // Asks the disk: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, DocumentCommandError>(handler.handle(&query)?))
        .await
        .report_failure()
}
