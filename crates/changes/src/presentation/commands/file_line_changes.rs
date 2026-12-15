use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::line_hunk_view::LineHunkView;
use crate::application::queries::read_file_line_changes_query::ReadFileLineChangesQuery;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// The lines of `path` on disk that differ from `HEAD`, as hunks for the editor gutter (an
/// untracked file is all added; a clean or binary file has none).
#[tauri::command]
pub async fn file_line_changes(
    changes: State<'_, ChangesHandlers>,
    query: ReadFileLineChangesQuery,
) -> Result<Vec<LineHunkView>, ChangesCommandError> {
    let handler = changes.read_file_line_changes.clone();
    // Runs git and reads the file: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ChangesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
