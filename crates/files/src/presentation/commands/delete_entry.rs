use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::delete_entry_command::DeleteEntryCommand;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Moves a file or folder to the system trash (never deletes for good).
#[tauri::command]
pub async fn delete_entry(
    files: State<'_, FileHandlers>,
    command: DeleteEntryCommand,
) -> Result<(), FilesCommandError> {
    let handler = files.delete_entry.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
