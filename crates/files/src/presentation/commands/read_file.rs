use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::file_content_view::FileContentView;
use crate::application::queries::read_file_query::ReadFileQuery;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Opens a file for the editor: `text` with its version, or `binary` / `tooLarge`.
#[tauri::command]
pub async fn read_file(
    files: State<'_, FileHandlers>,
    query: ReadFileQuery,
) -> Result<FileContentView, FilesCommandError> {
    let handler = files.read_file.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
