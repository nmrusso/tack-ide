use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::catalog_document_view::CatalogDocumentView;
use crate::application::queries::read_catalog_item_query::ReadCatalogItemQuery;
use crate::presentation::commands::catalog_command_error::CatalogCommandError;
use crate::wiring::CatalogHandlers;

/// A listed item's file, split into frontmatter and Markdown body.
#[tauri::command]
pub async fn read_catalog_item(
    catalog: State<'_, CatalogHandlers>,
    query: ReadCatalogItemQuery,
) -> Result<CatalogDocumentView, CatalogCommandError> {
    let handler = catalog.read_catalog_item.clone();
    run_blocking(move || Ok::<_, CatalogCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
