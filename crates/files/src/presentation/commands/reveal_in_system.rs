use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::reveal_in_system_command::RevealInSystemCommand;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Shows an entry (or the root) in the desktop file manager.
#[tauri::command]
pub async fn reveal_in_system(
    files: State<'_, FileHandlers>,
    command: RevealInSystemCommand,
) -> Result<(), FilesCommandError> {
    let handler = files.reveal_in_system.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
