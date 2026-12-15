use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::watch_catalog_command::WatchCatalogCommand;
use crate::presentation::commands::catalog_command_error::CatalogCommandError;
use crate::wiring::CatalogHandlers;

/// Follows the user's catalog folders and the working tree's own: changes arrive as the
/// `catalogChangedEvent` event.
#[tauri::command]
pub async fn watch_catalog(
    catalog: State<'_, CatalogHandlers>,
    command: WatchCatalogCommand,
) -> Result<(), CatalogCommandError> {
    let handler = catalog.watch_catalog.clone();
    run_blocking(move || Ok::<_, CatalogCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
