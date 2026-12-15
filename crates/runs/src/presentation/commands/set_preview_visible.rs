use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::set_preview_visible_command::SetPreviewVisibleCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Shows or hides a preview.
#[tauri::command]
pub async fn set_preview_visible(
    runs: State<'_, RunHandlers>,
    command: SetPreviewVisibleCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.set_preview_visible.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
