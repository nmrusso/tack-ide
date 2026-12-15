use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use files::{EntryChangeListener, EntryChanges, EntrySubscriptionId, EntryWatcher};
use shared::{FailureCause, MutexExt};

use crate::application::ports::artifact_change_listener::ArtifactChangeListener;
use crate::application::ports::artifact_watcher::ArtifactWatcher;
use crate::domain::model::watch_scope::WatchScope;
use crate::domain::types::workflow_error::WorkflowError;

/// `ArtifactWatcher` over the Files module's shared `EntryWatcher`: one subscription per
/// followed working tree, to the scope's entries (ignored or not, `.git` left out; debounced),
/// whose changes reach the tree's listener as the paths, relative to the root as asked for,
/// that the scope covers.
pub(crate) struct ModuleArtifactWatcher {
    entries: Arc<dyn EntryWatcher>,
    /// Each followed root, as asked for, and its subscription.
    watches: Mutex<HashMap<PathBuf, EntrySubscriptionId>>,
}

impl ModuleArtifactWatcher {
    pub(crate) fn new(entries: Arc<dyn EntryWatcher>) -> Self {
        Self {
            entries,
            watches: Mutex::new(HashMap::new()),
        }
    }
}

impl ArtifactWatcher for ModuleArtifactWatcher {
    fn watch(
        &self,
        root: &Path,
        scope: WatchScope,
        listener: Arc<dyn ArtifactChangeListener>,
    ) -> Result<(), WorkflowError> {
        let entries: Vec<String> = scope.entries().map(str::to_owned).collect();
        let heard = Arc::new(ScopeListener {
            root: root.to_path_buf(),
            scope,
            listener,
        });
        let mut watches = self.watches.lock_unpoisoned();
        // The new subscription first: the folder's watch never stops in between.
        let subscription = self
            .entries
            .subscribe(root, &entries, heard)
            .map_err(|error| WorkflowError::Watch {
                path: root.display().to_string(),
                source: FailureCause::new(error),
            })?;
        if let Some(previous) = watches.insert(root.to_path_buf(), subscription) {
            self.entries.unsubscribe(previous);
        }
        Ok(())
    }

    fn unwatch(&self, root: &Path) {
        let mut watches = self.watches.lock_unpoisoned();
        if let Some(subscription) = watches.remove(root) {
            self.entries.unsubscribe(subscription);
        }
    }

    fn unwatch_all(&self) -> usize {
        let mut watches = self.watches.lock_unpoisoned();
        let count = watches.len();
        for (_, subscription) in watches.drain() {
            self.entries.unsubscribe(subscription);
        }
        count
    }
}

/// Tells a followed tree's listener which changed paths its scope covers. "Everything" (the
/// watcher lost track) is every entry of the scope.
struct ScopeListener {
    root: PathBuf,
    scope: WatchScope,
    listener: Arc<dyn ArtifactChangeListener>,
}

impl EntryChangeListener for ScopeListener {
    fn changed(&self, changes: &EntryChanges) {
        let changed: Vec<String> = if changes.is_everything() {
            self.scope.entries().map(str::to_owned).collect()
        } else {
            changes
                .paths()
                .iter()
                .filter(|path| self.scope.covers(path))
                .cloned()
                .collect()
        };
        if !changed.is_empty() {
            self.listener.changed(&self.root, changed);
        }
    }
}
