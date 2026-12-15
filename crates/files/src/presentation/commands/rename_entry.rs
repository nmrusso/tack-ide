use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::rename_entry_command::RenameEntryCommand;
use crate::application::mappers::entry_view::EntryView;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Renames a file or folder in place; never replaces an existing entry.
#[tauri::command]
pub async fn rename_entry(
    files: State<'_, FileHandlers>,
    command: RenameEntryCommand,
) -> Result<EntryView, FilesCommandError> {
    let handler = files.rename_entry.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
