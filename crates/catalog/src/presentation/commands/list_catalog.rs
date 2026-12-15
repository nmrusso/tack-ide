use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::catalog_item_view::CatalogItemView;
use crate::application::queries::list_catalog_query::ListCatalogQuery;
use crate::presentation::commands::catalog_command_error::CatalogCommandError;
use crate::wiring::CatalogHandlers;

/// Every skill, command, agent and prompt available in a working tree (project, user, enabled
/// plugins, Codex), in display order, overridden definitions marked.
#[tauri::command]
pub async fn list_catalog(
    catalog: State<'_, CatalogHandlers>,
    query: ListCatalogQuery,
) -> Result<Vec<CatalogItemView>, CatalogCommandError> {
    let handler = catalog.list_catalog.clone();
    run_blocking(move || Ok::<_, CatalogCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
