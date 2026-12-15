use std::sync::Arc;

use crate::application::mappers::catalog_document_view::CatalogDocumentView;
use crate::application::mappers::frontmatter_entry_view::FrontmatterEntryView;
use crate::application::queries::read_catalog_item_query::ReadCatalogItemQuery;
use crate::application::services::catalog_loader::CatalogLoader;
use crate::application::validations::absolute_path::absolute_path;
use crate::domain::model::frontmatter::Frontmatter;
use crate::domain::types::catalog_error::CatalogError;

/// The file of an item a listing returned, split into frontmatter and body. Any other path is
/// refused (`NotListed`).
///
/// Blocking (filesystem): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ReadCatalogItemHandler {
    loader: Arc<CatalogLoader>,
}

impl ReadCatalogItemHandler {
    pub(crate) fn new(loader: Arc<CatalogLoader>) -> Self {
        Self { loader }
    }

    pub fn handle(&self, query: ReadCatalogItemQuery) -> Result<CatalogDocumentView, CatalogError> {
        let path = absolute_path(&query.path)?;
        let text = self.loader.read_listed(&path)?;
        let (frontmatter, body) = Frontmatter::split(&text);
        Ok(CatalogDocumentView {
            path: query.path,
            frontmatter: FrontmatterEntryView::all(&frontmatter),
            body: body.to_owned(),
        })
    }
}
