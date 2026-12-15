use std::sync::Arc;

use crate::application::ports::catalog_change_listener::CatalogChangeListener;
use crate::domain::types::catalog_error::CatalogError;
use crate::domain::types::catalog_scope::CatalogScope;
use crate::domain::types::watch_target::WatchTarget;

/// Port: follows catalog folders on disk.
pub trait CatalogWatcher: Send + Sync {
    /// Starts (or replaces) following `targets` for `scope`; a change under any of their
    /// entries is reported to `listener` (debounced). A target folder that does not exist yet
    /// is followed once it appears (when another target of the scope sees it created).
    ///
    /// # Errors
    ///
    /// `CatalogError` when the watch cannot be started.
    fn watch(
        &self,
        scope: CatalogScope,
        targets: Vec<WatchTarget>,
        listener: Arc<dyn CatalogChangeListener>,
    ) -> Result<(), CatalogError>;

    /// Stops following `scope` (nothing happens when it is not followed).
    fn unwatch(&self, scope: &CatalogScope);

    /// Stops following every scope; returns how many were followed.
    fn unwatch_all(&self) -> usize;
}
