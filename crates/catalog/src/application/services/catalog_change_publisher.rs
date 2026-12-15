use std::sync::Arc;

use shared::EventBus;

use crate::application::ports::catalog_change_listener::CatalogChangeListener;
use crate::domain::events::catalog_changed::CatalogChanged;
use crate::domain::types::catalog_scope::CatalogScope;

/// Turns the watcher's change reports into `CatalogChanged` events.
pub(crate) struct CatalogChangePublisher {
    changes: Arc<dyn EventBus<CatalogChanged>>,
}

impl CatalogChangePublisher {
    pub(crate) fn new(changes: Arc<dyn EventBus<CatalogChanged>>) -> Self {
        Self { changes }
    }
}

impl CatalogChangeListener for CatalogChangePublisher {
    fn changed(&self, scope: &CatalogScope) {
        self.changes.publish(CatalogChanged {
            root: scope.root().map(std::path::Path::to_path_buf),
        });
    }
}
