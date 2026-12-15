use crate::domain::types::entry_changes::EntryChanges;

/// Port: told what changed under a folder it subscribed to (`EntryWatcher::subscribe`). Called
/// on the watcher's own thread, never while the watcher holds a lock: it may subscribe or
/// unsubscribe from here.
pub trait EntryChangeListener: Send + Sync {
    fn changed(&self, changes: &EntryChanges);
}
