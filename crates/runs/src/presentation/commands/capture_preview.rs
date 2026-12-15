use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::capture_preview_command::CapturePreviewCommand;
use crate::application::mappers::preview_snapshot_view::PreviewSnapshotView;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Saves a PNG of a preview (visible area, whole page or a region) under the app's data
/// folder.
#[tauri::command]
pub async fn capture_preview(
    runs: State<'_, RunHandlers>,
    command: CapturePreviewCommand,
) -> Result<PreviewSnapshotView, RunCommandError> {
    let handler = runs.capture_preview.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
