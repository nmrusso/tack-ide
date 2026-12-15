use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::watch_root_command::WatchRootCommand;
use crate::presentation::commands::files_command_error::FilesCommandError;
use crate::wiring::FileHandlers;

/// Starts reporting changes under the root as `filesChangedEvent`; returns the canonical root
/// the events carry.
#[tauri::command]
pub async fn watch_root(
    files: State<'_, FileHandlers>,
    command: WatchRootCommand,
) -> Result<String, FilesCommandError> {
    let handler = files.watch_root.clone();
    shared::run_blocking(move || Ok::<_, FilesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
