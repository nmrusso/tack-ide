use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::stop_preview_picking_command::StopPreviewPickingCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Back to navigation in a preview.
#[tauri::command]
pub async fn stop_preview_picking(
    runs: State<'_, RunHandlers>,
    command: StopPreviewPickingCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.stop_preview_picking.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
