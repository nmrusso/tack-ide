use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::set_preview_bounds_command::SetPreviewBoundsCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Moves a preview to its slot's rect (logical pixels of the window).
#[tauri::command]
pub async fn set_preview_bounds(
    runs: State<'_, RunHandlers>,
    command: SetPreviewBoundsCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.set_preview_bounds.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
