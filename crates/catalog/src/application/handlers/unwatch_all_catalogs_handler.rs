use std::sync::Arc;

use crate::application::commands::unwatch_all_catalogs_command::UnwatchAllCatalogsCommand;
use crate::application::ports::catalog_watcher::CatalogWatcher;

/// Stops following every catalog folder; returns how many scopes were followed.
#[derive(Clone)]
pub struct UnwatchAllCatalogsHandler {
    watcher: Arc<dyn CatalogWatcher>,
}

impl UnwatchAllCatalogsHandler {
    pub(crate) fn new(watcher: Arc<dyn CatalogWatcher>) -> Self {
        Self { watcher }
    }

    pub fn handle(&self, _command: UnwatchAllCatalogsCommand) -> usize {
        self.watcher.unwatch_all()
    }
}
