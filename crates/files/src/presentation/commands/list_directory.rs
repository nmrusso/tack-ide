use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::directory_entry_view::DirectoryEntryView;
use crate::application::queries::list_directory_query::ListDirectoryQuery;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// The entries of one folder of the tree, folders first.
#[tauri::command]
pub async fn list_directory(
    files: State<'_, FileHandlers>,
    query: ListDirectoryQuery,
) -> Result<Vec<DirectoryEntryView>, FilesCommandError> {
    let handler = files.list_directory.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
