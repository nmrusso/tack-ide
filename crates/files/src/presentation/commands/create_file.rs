use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::create_file_command::CreateFileCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Creates an empty file in a folder of the tree.
#[tauri::command]
pub async fn create_file(
    files: State<'_, FileHandlers>,
    command: CreateFileCommand,
) -> Result<EntryView, FilesCommandError> {
    let handler = files.create_file.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
