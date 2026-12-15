use std::path::Path;
use std::sync::Arc;

use crate::application::ports::entry_change_listener::EntryChangeListener;
use crate::domain::types::entry_subscription_id::EntrySubscriptionId;
use crate::domain::types::files_error::FilesError;

/// Port: follows some entries of folders for many subscribers (other modules), with one watch
/// per folder (canonical path) whoever asks: the union of the subscribers' entries, each
/// followed with everything under it whether the ignore rules match it or not (`.git` left
/// out), plus the folder's own entries. Symlinks are followed, within `WatchLimits`. Changes are debounced and told to each subscriber as
/// `EntryChanges` (paths relative to the folder it subscribed to).
pub trait EntryWatcher: Send + Sync {
    /// Starts telling `listener` about changes to `root`'s own entries and under `entries` (names
    /// of entries directly in `root`; one created later is followed too). Other subscribers of the
    /// folder lose nothing meanwhile.
    ///
    /// # Errors
    ///
    /// A `FilesError` when `root` is not an existing folder or cannot be watched.
    fn subscribe(
        &self,
        root: &Path,
        entries: &[String],
        listener: Arc<dyn EntryChangeListener>,
    ) -> Result<EntrySubscriptionId, FilesError>;

    /// Ends `subscription` (nothing happens when it is already over): its folder's watch then
    /// follows only what the remaining subscribers need, and stops with the last one.
    fn unsubscribe(&self, subscription: EntrySubscriptionId);
}
