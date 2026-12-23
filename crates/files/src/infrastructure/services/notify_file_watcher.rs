use std::collections::{BTreeSet, HashMap};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use notify::event::ModifyKind;
use notify::{Event, EventKind};
use shared::{DebounceWindows, Debouncer, EventBus, MutexExt, PathAlias};

use crate::application::ports::file_watcher::FileWatcher;
use crate::domain::events::files_changed::FilesChanged;
use crate::domain::model::changed_paths::ChangedPaths;
use crate::domain::model::file_root::FileRoot;
use crate::domain::types::files_error::FilesError;
use crate::domain::types::watch_limits::WatchLimits;
use crate::infrastructure::services::entry_watches::EntryWatches;
use crate::infrastructure::services::folder_watcher::{FolderWatcher, SharedWatcher};
use crate::infrastructure::services::ignore_rules::IgnoreRules;

/// What a root's watch covers.
#[derive(Clone)]
enum Extent {
    /// Every folder the ignore rules do not match, each watched without recursion. Symlinks are
    /// not followed.
    Tree(Arc<IgnoreRules>),
    /// The root's own entries, and some of them with what is under them, ignore rules or not.
    /// Shared with the root's follower: `watch_entries` changes them in place.
    Entries(Arc<EntryWatches>),
}

impl Extent {
    /// Watches what is under `root` as far as the extent goes. Returns how many watches failed
    /// (the inotify limit, a folder removed meanwhile).
    fn start(&self, watcher: &SharedWatcher, root: &Path) -> usize {
        match self {
            Self::Tree(rules) => watch_tree(rules, watcher, root),
            Self::Entries(entries) => entries.start(watcher),
        }
    }

    /// Something appeared, went away or was replaced at each of `changed`: the folders there are
    /// watched too. `found` is told what else is known to be new.
    fn refresh(
        &self,
        watcher: &SharedWatcher,
        changed: &BTreeSet<PathBuf>,
        found: &mut dyn FnMut(&Path),
    ) {
        match self {
            Self::Tree(rules) => {
                for path in changed {
                    if !path.is_symlink() && rules.is_watchable_new_directory(path) {
                        watch_tree(rules, watcher, path);
                        report_what_is_in(rules, path, found);
                    }
                }
            }
            Self::Entries(entries) => entries.refresh(watcher, changed, found),
        }
    }
}

/// Watches `directory` and the folders under it that `rules` do not match. Returns how many
/// watches failed.
fn watch_tree(rules: &IgnoreRules, watcher: &SharedWatcher, directory: &Path) -> usize {
    let mut watcher = watcher.lock_unpoisoned();
    let mut failed = 0;
    for folder in rules.watchable_directories(directory) {
        if let Err(error) = watcher.watch(&folder) {
            tracing::debug!(folder = %folder.display(), %error, "folder not watched");
            failed += 1;
        }
    }
    failed
}

/// Tells `found` what the new folder `directory` and the ones under it already hold: it was
/// created before they were watched, so nothing reported it.
fn report_what_is_in(rules: &IgnoreRules, directory: &Path, found: &mut dyn FnMut(&Path)) {
    for folder in rules.watchable_directories(directory) {
        let entries = std::fs::read_dir(&folder).into_iter().flatten().flatten();
        for entry in entries {
            found(&entry.path());
        }
    }
}

/// `FileWatcher` over `notify` (`FolderWatcher`: inotify on Linux, FSEvents on macOS).
///
/// A whole root (`watch`): every folder of it that the ignore rules do not match is watched
/// without recursion (`node_modules`, `target` and `.git` are never watched); folders that
/// appear later are added as they are reported, before the burst is published, with what they
/// already hold. Links are not
/// followed. Some entries of a root (`watch_entries`): the root without recursion and the folders
/// at and under each entry, links followed, within `WatchLimits` (`EntryWatches`), the ones
/// created later included; watching other entries of a root already watched that way changes
/// its watch in place (no burst under way is lost, no thread is restarted). Events are coalesced
/// per root (`Debouncer`, by the windows it is built with) and published as one `FilesChanged`
/// per burst. Unwatching a root stops its debouncer, dropping a burst still gathering.
pub(crate) struct NotifyFileWatcher {
    changes: Arc<dyn EventBus<FilesChanged>>,
    windows: DebounceWindows,
    rules: Arc<IgnoreRules>,
    limits: WatchLimits,
    roots: Mutex<HashMap<FileRoot, Watch>>,
}

/// One watched root. Dropping it stops the debouncer first (waiting for a burst being
/// published), then the watcher.
struct Watch {
    _debouncer: Debouncer<notify::Result<Event>>,
    watcher: SharedWatcher,
    extent: Extent,
}

impl Watch {
    /// Follows `wanted` instead of the entries followed so far, on the same watcher. `false`
    /// (nothing done) when the root is watched whole: it is then started again.
    fn change_entries(&self, wanted: BTreeSet<OsString>) -> bool {
        let Extent::Entries(entries) = &self.extent else {
            return false;
        };
        entries.change(&self.watcher, wanted);
        true
    }
}

impl NotifyFileWatcher {
    pub(crate) fn new(
        changes: Arc<dyn EventBus<FilesChanged>>,
        windows: DebounceWindows,
        rules: Arc<IgnoreRules>,
        limits: WatchLimits,
    ) -> Self {
        Self {
            changes,
            windows,
            rules,
            limits,
            roots: Mutex::new(HashMap::new()),
        }
    }

    fn start(&self, root: &FileRoot, extent: Extent) -> Result<(), FilesError> {
        let failed = |reason: String| FilesError::Watch {
            root: root.as_path().display().to_string(),
            reason,
        };
        // The follower adds new folders to the watcher, which is built after the debouncer
        // (its events go there).
        let following = Arc::new(OnceLock::new());
        let real =
            dunce::canonicalize(root.as_path()).unwrap_or_else(|_| root.as_path().to_path_buf());
        let follower = RootFollower {
            root: root.clone(),
            alias: PathAlias::new(root.as_path(), real),
            extent: extent.clone(),
            watcher: following.clone(),
            changes: self.changes.clone(),
        };
        let debouncer = Debouncer::start("files-watcher", self.windows, move |events| {
            follower.publish(events);
        })
        .map_err(|e| failed(e.to_string()))?;
        let events = debouncer.input();
        let watcher = FolderWatcher::new(move |event| {
            // Refused only once the root is unwatched: nothing to do then.
            events.send(event);
        })
        .map_err(|e| failed(e.to_string()))?;
        let watcher: SharedWatcher = Arc::new(Mutex::new(watcher));
        following.set(Arc::downgrade(&watcher)).ok();
        // The root itself must be watched; a subfolder that cannot be is only logged.
        watcher
            .lock_unpoisoned()
            .watch(root.as_path())
            .map_err(|e| failed(e.to_string()))?;
        let unwatched = extent.start(&watcher, root.as_path());
        if unwatched > 0 {
            tracing::warn!(
                root = %root.as_path().display(),
                unwatched,
                "some folders are not watched (watch limit?)"
            );
        }
        let replaced = self.roots.lock_unpoisoned().insert(
            root.clone(),
            Watch {
                _debouncer: debouncer,
                watcher,
                extent,
            },
        );
        // Dropped unlocked: it waits for a burst being published.
        drop(replaced);
        Ok(())
    }
}

/// Turns one root's bursts of raw events into `FilesChanged`, following the folders that
/// appear.
struct RootFollower {
    root: FileRoot,
    /// The root as given and as the watcher may report it (links followed: FSEvents on macOS).
    alias: PathAlias,
    extent: Extent,
    /// Set once the watcher is built.
    watcher: Arc<OnceLock<Weak<Mutex<FolderWatcher>>>>,
    changes: Arc<dyn EventBus<FilesChanged>>,
}

impl RootFollower {
    /// One burst: new folders are watched first, then the changed paths are published.
    fn publish(&self, events: Vec<notify::Result<Event>>) {
        let mut batch = ChangedPaths::new(self.root.clone());
        let mut replaced = BTreeSet::new();
        for event in events {
            self.record(event, &mut batch, &mut replaced);
        }
        if let Some(watcher) = self.watcher.get().and_then(Weak::upgrade) {
            self.extent
                .refresh(&watcher, &replaced, &mut |path| batch.add(path));
        }
        if let Some(event) = batch.take() {
            self.changes.publish(event);
        }
    }

    /// Adds what `event` says changed to `batch`, and to `replaced` the paths where something
    /// appeared or went away, each spelled from the root as given.
    fn record(
        &self,
        event: notify::Result<Event>,
        batch: &mut ChangedPaths,
        replaced: &mut BTreeSet<PathBuf>,
    ) {
        let event = match event {
            Ok(event) => event,
            Err(error) => {
                tracing::warn!(%error, "file watcher error: refreshing everything");
                batch.mark_everything();
                return;
            }
        };
        if event.need_rescan() {
            batch.mark_everything();
        }
        // Opening or reading a file changes nothing.
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        let paths: Vec<PathBuf> = event
            .paths
            .iter()
            .map(|path| self.alias.to_given(path).into_owned())
            .collect();
        if matches!(
            event.kind,
            EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
        ) {
            replaced.extend(paths.iter().cloned());
        }
        for path in &paths {
            batch.add(path);
        }
    }
}

impl FileWatcher for NotifyFileWatcher {
    fn watch(&self, root: &FileRoot) -> Result<(), FilesError> {
        self.start(root, Extent::Tree(self.rules.clone()))
    }

    fn watch_entries(&self, root: &FileRoot, entries: &[String]) -> Result<(), FilesError> {
        let entries: BTreeSet<OsString> = entries.iter().map(OsString::from).collect();
        let changed = self
            .roots
            .lock_unpoisoned()
            .get(root)
            .is_some_and(|watch| watch.change_entries(entries.clone()));
        if changed {
            return Ok(());
        }
        let watches = EntryWatches::new(root.as_path(), entries, self.limits);
        self.start(root, Extent::Entries(Arc::new(watches)))
    }

    fn unwatch(&self, root: &FileRoot) {
        let removed = self.roots.lock_unpoisoned().remove(root);
        // Dropped unlocked: it waits for a burst being published.
        drop(removed);
    }
}
