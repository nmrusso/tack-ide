use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::set_base_branch_command::SetBaseBranchCommand;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// Chooses the base branch of the repository `directory` is in; then `changesUpdatedEvent`
/// fires.
#[tauri::command]
pub async fn set_base_branch(
    changes: State<'_, ChangesHandlers>,
    command: SetBaseBranchCommand,
) -> Result<(), ChangesCommandError> {
    let handler = changes.set_base_branch.clone();
    // Runs git: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ChangesCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
