use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::unwatch_catalog_command::UnwatchCatalogCommand;
use crate::presentation::commands::catalog_command_error::CatalogCommandError;
use crate::wiring::CatalogHandlers;

/// Stops following a working tree's own catalog folders.
#[tauri::command]
pub fn unwatch_catalog(
    catalog: State<'_, CatalogHandlers>,
    command: UnwatchCatalogCommand,
) -> Result<(), CatalogCommandError> {
    catalog.unwatch_catalog.handle(command).report_failure()
}
