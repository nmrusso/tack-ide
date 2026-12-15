use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::duplicate_entry_command::DuplicateEntryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Copies a file or folder next to itself (`name copy`, `name copy 2`…).
#[tauri::command]
pub async fn duplicate_entry(
    files: State<'_, FileHandlers>,
    command: DuplicateEntryCommand,
) -> Result<EntryView, FilesCommandError> {
    let handler = files.duplicate_entry.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
