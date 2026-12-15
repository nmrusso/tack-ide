use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::revision_content_view::RevisionContentView;
use crate::application::queries::read_file_at_revision_query::ReadFileAtRevisionQuery;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// One side of a file diff: the file at `revision`, or on disk when `revision` is `null`.
#[tauri::command]
pub async fn read_file_at_revision(
    changes: State<'_, ChangesHandlers>,
    query: ReadFileAtRevisionQuery,
) -> Result<RevisionContentView, ChangesCommandError> {
    let handler = changes.read_file_at_revision.clone();
    // Runs git and reads files: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ChangesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
