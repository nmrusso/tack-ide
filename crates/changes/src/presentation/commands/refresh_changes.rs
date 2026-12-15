use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::refresh_changes_command::RefreshChangesCommand;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// Fires `changesUpdatedEvent` for the worktree `directory` is in, so every view of its changes
/// reads them again.
#[tauri::command]
pub async fn refresh_changes(
    changes: State<'_, ChangesHandlers>,
    command: RefreshChangesCommand,
) -> Result<(), ChangesCommandError> {
    let handler = changes.refresh_changes.clone();
    // Runs git (to find the worktree): keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ChangesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
