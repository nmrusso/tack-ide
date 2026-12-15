use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::start_preview_picking_command::StartPreviewPickingCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Turns on Element or Capture mode in a preview; marks arrive as `preview-picked`.
#[tauri::command]
pub async fn start_preview_picking(
    runs: State<'_, RunHandlers>,
    command: StartPreviewPickingCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.start_preview_picking.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
