use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::unwatch_root_command::UnwatchRootCommand;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Stops reporting changes under the root (once every watcher of it stopped).
#[tauri::command]
pub async fn unwatch_root(
    files: State<'_, FileHandlers>,
    command: UnwatchRootCommand,
) -> Result<(), FilesCommandError> {
    let handler = files.unwatch_root.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
