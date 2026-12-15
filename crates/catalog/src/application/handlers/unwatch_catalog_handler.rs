use std::sync::Arc;

use crate::application::commands::unwatch_catalog_command::UnwatchCatalogCommand;
use crate::application::ports::catalog_watcher::CatalogWatcher;
use crate::application::services::catalog_loader::CatalogLoader;
use crate::application::validations::absolute_path::absolute_path;
use crate::domain::types::catalog_error::CatalogError;
use crate::domain::types::catalog_scope::CatalogScope;

/// Stops following a working tree's own catalog folders (any root: releasing is always safe)
/// and forgets what its listing returned.
#[derive(Clone)]
pub struct UnwatchCatalogHandler {
    watcher: Arc<dyn CatalogWatcher>,
    loader: Arc<CatalogLoader>,
}

impl UnwatchCatalogHandler {
    pub(crate) fn new(watcher: Arc<dyn CatalogWatcher>, loader: Arc<CatalogLoader>) -> Self {
        Self { watcher, loader }
    }

    pub fn handle(&self, command: UnwatchCatalogCommand) -> Result<(), CatalogError> {
        let root = absolute_path(&command.root)?;
        self.loader.forget(&root);
        self.watcher.unwatch(&CatalogScope::Project(root));
        Ok(())
    }
}
