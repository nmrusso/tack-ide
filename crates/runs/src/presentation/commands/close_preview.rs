use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::close_preview_command::ClosePreviewCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Closes a preview.
#[tauri::command]
pub async fn close_preview(
    runs: State<'_, RunHandlers>,
    command: ClosePreviewCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.close_preview.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
