use crate::domain::model::file_root::FileRoot;
use crate::domain::types::files_error::FilesError;

/// Port: watching a root for changes made by anyone (agents, editors, git). The implementation
/// publishes debounced `FilesChanged` events on the bus it was built with.
pub trait FileWatcher: Send + Sync {
    /// Starts watching `root` (folders the ignore rules match are not watched).
    ///
    /// # Errors
    ///
    /// A `FilesError` when the watch cannot be started.
    fn watch(&self, root: &FileRoot) -> Result<(), FilesError>;

    /// Starts watching only `entries` of `root` (names of entries directly in it), each followed
    /// with everything under it whether the ignore rules match it or not, plus the root's own
    /// entries (so an entry created later is noticed and followed). Symlinks are followed, each
    /// folder once; past `WatchLimits` (logged) the folders left are not watched and the rest
    /// keeps working. Replaces any watch of `root`.
    ///
    /// # Errors
    ///
    /// A `FilesError` when the watch cannot be started.
    fn watch_entries(&self, root: &FileRoot, entries: &[String]) -> Result<(), FilesError>;

    /// Stops watching `root`; nothing happens when it was not watched.
    fn unwatch(&self, root: &FileRoot);
}
