use std::path::Path;
use std::sync::Arc;

use crate::application::ports::catalog_sources::CatalogSources;
use crate::application::services::listed_paths::ListedPaths;
use crate::domain::model::catalog::Catalog;
use crate::domain::model::catalog_item::CatalogItem;
use crate::domain::types::catalog_error::CatalogError;

/// Finds and reads every definition available in a working tree into a `Catalog`, and keeps
/// what it listed (the only files `read` serves).
pub(crate) struct CatalogLoader {
    sources: Arc<dyn CatalogSources>,
    listed: ListedPaths,
}

impl CatalogLoader {
    pub(crate) fn new(sources: Arc<dyn CatalogSources>) -> Self {
        Self {
            sources,
            listed: ListedPaths::default(),
        }
    }

    /// Only each file's header is read (what the listing shows comes from there). A file that
    /// cannot be read is still listed (by its location's name, without a description): it
    /// exists, and opening it says why it cannot be shown.
    pub(crate) fn load(&self, root: Option<&Path>) -> Catalog {
        let items: Vec<CatalogItem> = self
            .sources
            .locate(root)
            .into_iter()
            .map(|file| {
                let text = self
                    .sources
                    .read_header(&file.path)
                    .unwrap_or_else(|error| {
                        tracing::warn!(%error, "catalog definition not readable");
                        String::new()
                    });
                CatalogItem::from_file(file, &text)
            })
            .collect();
        self.listed
            .record(root, items.iter().map(|item| item.path().to_path_buf()));
        Catalog::new(items)
    }

    /// Forgets what the listing of `root` returned: its files are no longer served until it is
    /// listed again.
    pub(crate) fn forget(&self, root: &Path) {
        self.listed.forget(Some(root));
    }

    /// The text of a file a listing returned; `NotListed` for any other.
    pub(crate) fn read_listed(&self, path: &Path) -> Result<String, CatalogError> {
        if !self.listed.contains(path) {
            return Err(CatalogError::NotListed(path.display().to_string()));
        }
        self.sources.read(path)
    }
}
