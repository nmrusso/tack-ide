use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::file_match_view::FileMatchView;
use crate::application::queries::find_files_query::FindFilesQuery;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Finds files under the root by name (fuzzy), best first.
#[tauri::command]
pub async fn find_files(
    files: State<'_, FileHandlers>,
    query: FindFilesQuery,
) -> Result<Vec<FileMatchView>, FilesCommandError> {
    let handler = files.find_files.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
