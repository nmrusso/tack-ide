use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::navigate_preview_command::NavigatePreviewCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Takes a preview to a loopback URL, back, forward, or reloads it; `preview-navigated`
/// reports where it is.
#[tauri::command]
pub async fn navigate_preview(
    runs: State<'_, RunHandlers>,
    command: NavigatePreviewCommand,
) -> Result<(), RunCommandError> {
    let handler = runs.navigate_preview.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
