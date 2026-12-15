use std::path::Path;
use std::sync::Arc;

use crate::application::ports::artifact_change_listener::ArtifactChangeListener;
use crate::domain::model::watch_scope::WatchScope;
use crate::domain::types::workflow_error::WorkflowError;

/// Port: follows changes on disk under a working tree.
pub trait ArtifactWatcher: Send + Sync {
    /// Starts (or replaces) watching `scope` under `root`. Changes are reported to `listener`,
    /// debounced, as paths relative to `root` that `scope` covers.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when the watch cannot be started.
    fn watch(
        &self,
        root: &Path,
        scope: WatchScope,
        listener: Arc<dyn ArtifactChangeListener>,
    ) -> Result<(), WorkflowError>;

    /// Stops watching `root` (nothing happens when it is not watched).
    fn unwatch(&self, root: &Path);

    /// Stops watching every root; returns how many were watched.
    fn unwatch_all(&self) -> usize;
}
