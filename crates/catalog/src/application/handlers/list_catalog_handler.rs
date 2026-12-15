use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::catalog_item_view::CatalogItemView;
use crate::application::queries::list_catalog_query::ListCatalogQuery;
use crate::application::services::catalog_loader::CatalogLoader;
use crate::application::validations::known_root::known_root;
use crate::domain::types::catalog_error::CatalogError;

/// Every skill, command, agent and prompt available in a working tree, grouped by source
/// (project, user, plugins, Codex), with the definitions another one overrides marked.
///
/// Blocking (filesystem): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct ListCatalogHandler {
    loader: Arc<CatalogLoader>,
    roots: RootAllowList,
}

impl ListCatalogHandler {
    pub(crate) fn new(loader: Arc<CatalogLoader>, roots: RootAllowList) -> Self {
        Self { loader, roots }
    }

    pub fn handle(&self, query: ListCatalogQuery) -> Result<Vec<CatalogItemView>, CatalogError> {
        let root = query
            .root
            .as_deref()
            .map(|root| known_root(root, &self.roots))
            .transpose()?;
        let catalog = self.loader.load(root.as_deref());
        Ok(catalog.items().iter().map(CatalogItemView::from).collect())
    }
}
