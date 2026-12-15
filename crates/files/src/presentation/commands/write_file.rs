use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::write_file_command::WriteFileCommand;
use crate::application::mappers::file_version_view::FileVersionView;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Saves a file; rejects with `fileChangedSinceRead` when it changed on disk since it was read
/// (unless `overwrite`). Returns the new version.
#[tauri::command]
pub async fn write_file(
    files: State<'_, FileHandlers>,
    command: WriteFileCommand,
) -> Result<FileVersionView, FilesCommandError> {
    let handler = files.write_file.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
