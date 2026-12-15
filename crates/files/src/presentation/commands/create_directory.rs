use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::create_directory_command::CreateDirectoryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Creates a folder in a folder of the tree.
#[tauri::command]
pub async fn create_directory(
    files: State<'_, FileHandlers>,
    command: CreateDirectoryCommand,
) -> Result<EntryView, FilesCommandError> {
    let handler = files.create_directory.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
