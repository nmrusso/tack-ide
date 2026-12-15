use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex, Weak};
use std::thread;

use shared::{BroadcastEventBus, EventBus, EventSubscription, MutexExt, SharedError};

use crate::application::ports::entry_change_listener::EntryChangeListener;
use crate::application::ports::entry_watcher::EntryWatcher;
use crate::application::ports::file_system::FileSystem;
use crate::application::ports::file_watcher::FileWatcher;
use crate::domain::events::files_changed::FilesChanged;
use crate::domain::model::file_root::FileRoot;
use crate::domain::types::entry_changes::EntryChanges;
use crate::domain::types::entry_subscription_id::EntrySubscriptionId;
use crate::domain::types::files_error::FilesError;

/// Builds the `FileWatcher` that publishes on the bus it is given.
type WatcherOn = Box<dyn Fn(Arc<dyn EventBus<FilesChanged>>) -> Arc<dyn FileWatcher> + Send + Sync>;

/// `EntryWatcher` over one `FileWatcher` (`watch_entries`): each folder (canonical) is watched
/// once with the union of its subscribers' entries, re-armed as they come and go, and unwatched
/// with the last one.
///
/// The `FileWatcher` publishes on a private bus; one thread (`tack-entries`) hands each burst
/// to the subscribers of its folder, after releasing the lock, so a listener may subscribe or
/// unsubscribe. The `FileWatcher` and that thread exist only while there is a subscription: the
/// last `unsubscribe` drops the watcher, which closes its bus and ends the thread (the app's
/// exit and a page reload leave no thread behind).
pub(crate) struct MultiplexedEntryWatcher {
    inner: Arc<Inner>,
}

struct Inner {
    files: Arc<dyn FileSystem>,
    watcher_on: WatcherOn,
    /// Itself, for the dispatching thread (which must not keep it alive).
    me: Weak<Self>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    issued: u64,
    subscriptions: BTreeMap<EntrySubscriptionId, Subscription>,
    /// The entries each followed folder is watched with.
    armed: HashMap<FileRoot, Vec<String>>,
    running: Option<Running>,
    /// How many times a `FileWatcher` was started: a dispatching thread only serves its own.
    generations: u64,
}

struct Subscription {
    root: FileRoot,
    entries: BTreeSet<String>,
    listener: Arc<dyn EntryChangeListener>,
}

/// The `FileWatcher` of the current subscriptions.
struct Running {
    generation: u64,
    watcher: Arc<dyn FileWatcher>,
}

impl MultiplexedEntryWatcher {
    /// `files` resolves the folders asked for; `watcher_on` builds the `FileWatcher` publishing
    /// on the bus it is given (once per run of subscriptions).
    pub(crate) fn new(
        files: Arc<dyn FileSystem>,
        watcher_on: impl Fn(Arc<dyn EventBus<FilesChanged>>) -> Arc<dyn FileWatcher>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            inner: Arc::new_cyclic(|me| Inner {
                files,
                watcher_on: Box::new(watcher_on),
                me: me.clone(),
                state: Mutex::new(State::default()),
            }),
        }
    }
}

impl Inner {
    /// The canonical folder `root` names.
    fn folder(&self, root: &Path) -> Result<FileRoot, FilesError> {
        let canonical = self.files.canonicalize(root)?;
        if !canonical.is_dir() {
            return Err(FilesError::NotADirectory(root.display().to_string()));
        }
        FileRoot::new(canonical)
    }

    /// The running `FileWatcher`, started (with its dispatching thread) when there is none.
    fn running(
        &self,
        state: &mut State,
        root: &FileRoot,
    ) -> Result<Arc<dyn FileWatcher>, FilesError> {
        if let Some(running) = &state.running {
            return Ok(running.watcher.clone());
        }
        let bus: Arc<dyn EventBus<FilesChanged>> =
            Arc::new(BroadcastEventBus::<FilesChanged>::default());
        let changes = bus.subscribe();
        let watcher = (self.watcher_on)(bus);
        let generation = state.generations + 1;
        let me = self.me.clone();
        thread::Builder::new()
            .name("tack-entries".to_owned())
            .spawn(move || dispatch(changes, &me, generation))
            .map_err(|error| FilesError::Watch {
                root: root.as_path().display().to_string(),
                reason: error.to_string(),
            })?;
        state.generations = generation;
        state.running = Some(Running {
            generation,
            watcher: watcher.clone(),
        });
        Ok(watcher)
    }

    /// The subscribers of `generation`'s bursts at `change.root`, with what each hears.
    fn concerned(
        &self,
        change: &FilesChanged,
        generation: u64,
    ) -> Vec<(Arc<dyn EntryChangeListener>, EntryChanges)> {
        let state = self.state.lock_unpoisoned();
        if state.running.as_ref().map(|running| running.generation) != Some(generation) {
            return Vec::new();
        }
        state
            .subscriptions
            .values()
            .filter(|subscription| subscription.root == change.root)
            .filter_map(|subscription| {
                EntryChanges::of(change, &subscription.entries)
                    .map(|changes| (subscription.listener.clone(), changes))
            })
            .collect()
    }
}

impl State {
    /// Every entry the subscribers of `root` need, once and in order; `None` when it has none.
    fn needed_at(&self, root: &FileRoot) -> Option<Vec<String>> {
        let mut subscribed = false;
        let mut entries = BTreeSet::new();
        for subscription in self.subscriptions.values() {
            if &subscription.root == root {
                subscribed = true;
                entries.extend(subscription.entries.iter().cloned());
            }
        }
        subscribed.then(|| entries.into_iter().collect())
    }

    /// The running `FileWatcher` once nobody subscribes any more (to drop unlocked).
    fn idle(&mut self) -> Option<Running> {
        if self.subscriptions.is_empty() {
            self.armed.clear();
            self.running.take()
        } else {
            None
        }
    }
}

impl EntryWatcher for MultiplexedEntryWatcher {
    fn subscribe(
        &self,
        root: &Path,
        entries: &[String],
        listener: Arc<dyn EntryChangeListener>,
    ) -> Result<EntrySubscriptionId, FilesError> {
        let inner = &self.inner;
        let folder = inner.folder(root)?;
        let mut state = inner.state.lock_unpoisoned();
        let watcher = inner.running(&mut state, &folder)?;
        let mut wanted: BTreeSet<String> = state
            .needed_at(&folder)
            .unwrap_or_default()
            .into_iter()
            .collect();
        wanted.extend(entries.iter().cloned());
        let wanted: Vec<String> = wanted.into_iter().collect();
        if state.armed.get(&folder) != Some(&wanted) {
            if let Err(error) = watcher.watch_entries(&folder, &wanted) {
                let idle = state.idle();
                drop(state);
                // Dropped unlocked: it waits for its threads.
                drop(idle);
                return Err(error);
            }
            state.armed.insert(folder.clone(), wanted);
        }
        state.issued += 1;
        let id = EntrySubscriptionId::new(state.issued);
        state.subscriptions.insert(
            id,
            Subscription {
                root: folder,
                entries: entries.iter().cloned().collect(),
                listener,
            },
        );
        Ok(id)
    }

    fn unsubscribe(&self, subscription: EntrySubscriptionId) {
        let mut state = self.inner.state.lock_unpoisoned();
        let Some(gone) = state.subscriptions.remove(&subscription) else {
            return;
        };
        if let Some(watcher) = state
            .running
            .as_ref()
            .map(|running| running.watcher.clone())
        {
            match state.needed_at(&gone.root) {
                None => {
                    state.armed.remove(&gone.root);
                    watcher.unwatch(&gone.root);
                }
                Some(needed) if state.armed.get(&gone.root) != Some(&needed) => {
                    match watcher.watch_entries(&gone.root, &needed) {
                        Ok(()) => {
                            state.armed.insert(gone.root, needed);
                        }
                        Err(error) => tracing::warn!(%error, "folder not followed again"),
                    }
                }
                Some(_) => {}
            }
        }
        let idle = state.idle();
        drop(state);
        // Dropped unlocked: its bus closes and the dispatching thread ends.
        drop(idle);
    }
}

/// Until the bus closes (or the watcher is gone): each burst, to the subscribers it concerns.
fn dispatch(mut changes: EventSubscription<FilesChanged>, inner: &Weak<Inner>, generation: u64) {
    loop {
        match changes.blocking_recv() {
            Ok(change) => {
                let Some(inner) = inner.upgrade() else {
                    return;
                };
                for (listener, heard) in inner.concerned(&change, generation) {
                    listener.changed(&heard);
                }
            }
            Err(SharedError::EventBusLagged { skipped }) => {
                tracing::warn!(skipped, "followed folders' changes missed");
            }
            Err(_) => return,
        }
    }
}
