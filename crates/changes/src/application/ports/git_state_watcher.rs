use std::path::Path;
use std::sync::Arc;

use crate::application::ports::git_state_listener::GitStateListener;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::git_location::GitLocation;

/// Port: follows the git state of worktrees on disk — each one's own index and `HEAD`, and its
/// repository's refs — plus the working-tree file changes it is told about, and reports each
/// burst of changes once to a listener, debounced.
pub trait GitStateWatcher: Send + Sync {
    /// Starts (or replaces) watching the worktree at `location.root`; changes go to `listener`.
    ///
    /// # Errors
    ///
    /// A `ChangesError` when the watch cannot be started.
    fn watch(
        &self,
        location: &GitLocation,
        listener: Arc<dyn GitStateListener>,
    ) -> Result<(), ChangesError>;

    /// Stops watching the worktree at `root` (nothing happens when it is not watched).
    fn unwatch(&self, root: &Path);

    /// Files of the working tree at `root` changed (the Files module saw them): reported with
    /// the git state changes of the same burst. Nothing happens when `root` is not watched.
    fn working_tree_changed(&self, root: &Path);
}
