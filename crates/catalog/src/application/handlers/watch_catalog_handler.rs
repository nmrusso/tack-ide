use std::sync::Arc;

use shared::RootAllowList;

use crate::application::commands::watch_catalog_command::WatchCatalogCommand;
use crate::application::ports::catalog_change_listener::CatalogChangeListener;
use crate::application::ports::catalog_sources::CatalogSources;
use crate::application::ports::catalog_watcher::CatalogWatcher;
use crate::application::validations::known_root::known_root;
use crate::domain::types::catalog_error::CatalogError;
use crate::domain::types::catalog_scope::CatalogScope;

/// Follows the user's catalog folders and, given a working tree, its own; changes are
/// published as `CatalogChanged`.
///
/// Blocking (filesystem): run it on a blocking thread from async entry points.
#[derive(Clone)]
pub struct WatchCatalogHandler {
    sources: Arc<dyn CatalogSources>,
    watcher: Arc<dyn CatalogWatcher>,
    listener: Arc<dyn CatalogChangeListener>,
    roots: RootAllowList,
}

impl WatchCatalogHandler {
    pub(crate) fn new(
        sources: Arc<dyn CatalogSources>,
        watcher: Arc<dyn CatalogWatcher>,
        listener: Arc<dyn CatalogChangeListener>,
        roots: RootAllowList,
    ) -> Self {
        Self {
            sources,
            watcher,
            listener,
            roots,
        }
    }

    pub fn handle(&self, command: WatchCatalogCommand) -> Result<(), CatalogError> {
        let root = command
            .root
            .as_deref()
            .map(|root| known_root(root, &self.roots))
            .transpose()?;
        let mut scopes = vec![CatalogScope::User];
        scopes.extend(root.map(CatalogScope::Project));
        for scope in scopes {
            let targets = self.sources.watch_targets(&scope);
            self.watcher.watch(scope, targets, self.listener.clone())?;
        }
        Ok(())
    }
}
