use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::open_preview_command::OpenPreviewCommand;
use crate::application::mappers::preview_view::PreviewView;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Opens a preview (a native view above the app, at the slot's rect) on a run's URL or a
/// loopback URL. A run already previewed gets its preview back.
#[tauri::command]
pub async fn open_preview(
    runs: State<'_, RunHandlers>,
    command: OpenPreviewCommand,
) -> Result<PreviewView, RunCommandError> {
    let handler = runs.open_preview.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
