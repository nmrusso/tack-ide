use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::suspend_previews_command::SuspendPreviewsCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Hides every preview while an overlay of the app is open, and shows the visible ones again
/// after (`suspended: false`).
#[tauri::command]
pub async fn suspend_previews(
    runs: State<'_, RunHandlers>,
    command: SuspendPreviewsCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.suspend_previews.clone();
    run_blocking(move || {
        handler.handle(command);
        Ok::<_, RunCommandError>(())
    })
    .await
    .report_failure()
}
