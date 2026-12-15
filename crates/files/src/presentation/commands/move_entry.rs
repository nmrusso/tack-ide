use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::move_entry_command::MoveEntryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Moves a file or folder into another folder of the tree; never replaces an existing entry.
#[tauri::command]
pub async fn move_entry(
    files: State<'_, FileHandlers>,
    command: MoveEntryCommand,
) -> Result<EntryView, FilesCommandError> {
    let handler = files.move_entry.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
