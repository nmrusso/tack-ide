use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::queries::read_preview_snapshot_query::ReadPreviewSnapshotQuery;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// A snapshot the app saved, as a `data:image/png;base64,…` URL.
#[tauri::command]
pub async fn read_preview_snapshot(
    runs: State<'_, RunHandlers>,
    query: ReadPreviewSnapshotQuery,
) -> Result<String, RunCommandError> {
    let handler = runs.read_preview_snapshot.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
