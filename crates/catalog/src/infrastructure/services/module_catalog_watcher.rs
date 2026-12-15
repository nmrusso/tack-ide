use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, Weak};

use files::{
    EntryChangeListener, EntryChanges, EntrySubscriptionId, EntryWatcher, FileRoot, FileSystem,
};
use shared::MutexExt;

use crate::application::ports::catalog_change_listener::CatalogChangeListener;
use crate::application::ports::catalog_watcher::CatalogWatcher;
use crate::domain::types::catalog_error::CatalogError;
use crate::domain::types::catalog_scope::CatalogScope;
use crate::domain::types::watch_target::WatchTarget;

/// A followed folder and the canonical folder it is followed at (`None` while it does not
/// exist).
struct Target {
    spec: WatchTarget,
    armed: Option<FileRoot>,
}

/// A subscription of a scope to a folder, with the entries it asked for.
struct Subscribed {
    entries: Vec<String>,
    id: EntrySubscriptionId,
}

/// One followed scope: its folders, one subscription per folder they are armed at, and who
/// hears about them.
struct Watch {
    targets: Vec<Target>,
    subscriptions: HashMap<FileRoot, Subscribed>,
    listener: Arc<dyn CatalogChangeListener>,
}

type Watches = HashMap<CatalogScope, Watch>;

struct Inner {
    files: Arc<dyn FileSystem>,
    entries: Arc<dyn EntryWatcher>,
    /// Itself, for the subscriptions' listeners (which must not keep it alive).
    me: Weak<Self>,
    watches: Mutex<Watches>,
}

/// `CatalogWatcher` over the Files module's contract: each scope subscribes to the shared
/// `EntryWatcher` once per folder its targets are at, with their entries (the folder's own
/// entries plus each entry with everything under it; debounced), and its listener is told when
/// a change concerns one of them.
///
/// A target folder that does not exist yet (a project without `.claude/`) is armed when a change
/// shows up under another folder of the same scope (the project's root sees `.claude` appear);
/// the scope is then told it changed, since what was created with it was not seen. A target
/// folder that disappears is let go the same way.
pub(crate) struct ModuleCatalogWatcher {
    inner: Arc<Inner>,
}

impl ModuleCatalogWatcher {
    pub(crate) fn new(files: Arc<dyn FileSystem>, entries: Arc<dyn EntryWatcher>) -> Self {
        Self {
            inner: Arc::new_cyclic(|me| Inner {
                files,
                entries,
                me: me.clone(),
                watches: Mutex::new(HashMap::new()),
            }),
        }
    }
}

impl Inner {
    fn canonical(&self, dir: &Path) -> Option<FileRoot> {
        self.files
            .canonicalize(dir)
            .ok()
            .filter(|canonical| canonical.is_dir())
            .and_then(|canonical| FileRoot::new(canonical).ok())
    }

    /// Brings `watch`'s targets in line with the disk (folders that appeared are followed,
    /// folders that went away are let go) and its subscriptions with its targets. Returns
    /// whether any folder started being followed.
    fn refresh(&self, scope: &CatalogScope, watch: &mut Watch) -> bool {
        let mut appeared = HashSet::new();
        for target in &mut watch.targets {
            let now = self.canonical(&target.spec.dir);
            if now != target.armed {
                appeared.extend(now.clone());
                target.armed = now;
            }
        }
        let mut wanted: HashMap<FileRoot, BTreeSet<String>> = HashMap::new();
        for target in &watch.targets {
            if let Some(root) = &target.armed {
                wanted
                    .entry(root.clone())
                    .or_default()
                    .extend(target.spec.entries.iter().cloned());
            }
        }
        let entries = &self.entries;
        watch.subscriptions.retain(|root, subscribed| {
            let keep = wanted.contains_key(root);
            if !keep {
                entries.unsubscribe(subscribed.id);
            }
            keep
        });
        for (root, needed) in wanted {
            let needed: Vec<String> = needed.into_iter().collect();
            if watch
                .subscriptions
                .get(&root)
                .is_some_and(|subscribed| subscribed.entries == needed)
            {
                continue;
            }
            let listener = Arc::new(FolderListener {
                inner: self.me.clone(),
                scope: scope.clone(),
                root: root.clone(),
            });
            match entries.subscribe(root.as_path(), &needed, listener) {
                Ok(id) => {
                    let subscribed = Subscribed {
                        entries: needed,
                        id,
                    };
                    if let Some(previous) = watch.subscriptions.insert(root, subscribed) {
                        entries.unsubscribe(previous.id);
                    }
                }
                Err(error) => {
                    tracing::warn!(dir = %root.as_path().display(), %error, "catalog folder not followed");
                    if let Some(previous) = watch.subscriptions.remove(&root) {
                        entries.unsubscribe(previous.id);
                    }
                    // Tried again on the scope's next change.
                    for target in &mut watch.targets {
                        if target.armed.as_ref() == Some(&root) {
                            target.armed = None;
                        }
                    }
                }
            }
        }
        watch
            .targets
            .iter()
            .filter_map(|target| target.armed.as_ref())
            .any(|root| appeared.contains(root))
    }

    /// Ends every subscription of `watch`.
    fn release(&self, watch: Watch) {
        for (_, subscribed) in watch.subscriptions {
            self.entries.unsubscribe(subscribed.id);
        }
    }
}

impl CatalogWatcher for ModuleCatalogWatcher {
    fn watch(
        &self,
        scope: CatalogScope,
        targets: Vec<WatchTarget>,
        listener: Arc<dyn CatalogChangeListener>,
    ) -> Result<(), CatalogError> {
        let inner = &self.inner;
        let mut watch = Watch {
            targets: targets
                .into_iter()
                .map(|spec| Target { spec, armed: None })
                .collect(),
            subscriptions: HashMap::new(),
            listener,
        };
        let mut watches = inner.watches.lock_unpoisoned();
        // The new subscriptions first: a folder's watch never stops in between.
        inner.refresh(&scope, &mut watch);
        if let Some(previous) = watches.insert(scope, watch) {
            inner.release(previous);
        }
        Ok(())
    }

    fn unwatch(&self, scope: &CatalogScope) {
        let inner = &self.inner;
        let mut watches = inner.watches.lock_unpoisoned();
        if let Some(watch) = watches.remove(scope) {
            inner.release(watch);
        }
    }

    fn unwatch_all(&self) -> usize {
        let inner = &self.inner;
        let mut watches = inner.watches.lock_unpoisoned();
        let count = watches.len();
        for (_, watch) in watches.drain() {
            inner.release(watch);
        }
        count
    }
}

/// A scope's subscription to one folder: a change there may concern its targets armed at the
/// folder, or show one of its folders appearing or going away.
struct FolderListener {
    inner: Weak<Inner>,
    scope: CatalogScope,
    root: FileRoot,
}

impl EntryChangeListener for FolderListener {
    fn changed(&self, changes: &EntryChanges) {
        let Some(inner) = self.inner.upgrade() else {
            return;
        };
        let listener = {
            let mut watches = inner.watches.lock_unpoisoned();
            let Some(watch) = watches.get_mut(&self.scope) else {
                return;
            };
            let hit = changes.is_everything()
                || watch
                    .targets
                    .iter()
                    .filter(|target| target.armed.as_ref() == Some(&self.root))
                    .any(|target| changes.paths().iter().any(|path| target.spec.covers(path)));
            let appeared = inner.refresh(&self.scope, watch);
            (hit || appeared).then(|| watch.listener.clone())
        };
        // Told once the lock is released.
        if let Some(listener) = listener {
            listener.changed(&self.scope);
        }
    }
}
