use std::path::Path;
use std::sync::{Arc, Mutex};

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

#[cfg(target_os = "macos")]
use self::anchored::Folders;

/// A root's watcher, shared with its follower, which watches the folders that appear.
pub(crate) type SharedWatcher = Arc<Mutex<FolderWatcher>>;

/// The watched folders of one root, each without recursion: a change in a watched folder (one of
/// its entries appearing, changing or going away) or to the folder itself is reported, under the
/// path the folder was watched at. Nothing else is.
///
/// - Linux: one inotify watch per folder.
/// - macOS: FSEvents watches trees. `notify` rebuilds its stream (its thread stopped and joined,
///   every path given again) for each path added or removed that no recursive watch covers, and
///   it refuses paths past a twelfth of the open-files limit (all its streams together): a watch
///   per folder costs one rebuild each, ever larger, and a large tree crashed the process. So one
///   recursive watch per tree (an anchor: the first folder watched, the root, and each folder
///   reached through a link outside the trees already anchored, or on another volume), and the
///   watched folders filter what it reports, as inotify would: the creation of a watched folder
///   itself is reported only by its parent. FSEvents may report a change made just before a tree
///   was anchored: in the anchor's first seconds, a path whose status last changed (`ctime`)
///   before the anchor is not reported. It also reports a path again in a later batch with the
///   same flags: a path whose status (inode, `ctime`) has not changed since it was reported with
///   the same kind of change is not reported again.
pub(crate) struct FolderWatcher {
    watcher: RecommendedWatcher,
    #[cfg(target_os = "macos")]
    folders: Arc<Mutex<Folders>>,
}

#[cfg(not(target_os = "macos"))]
impl FolderWatcher {
    /// A watcher that hands each event, or failure, to `handler` on `notify`'s thread.
    pub(crate) fn new<F>(handler: F) -> notify::Result<Self>
    where
        F: FnMut(notify::Result<Event>) + Send + 'static,
    {
        Ok(Self {
            watcher: notify::recommended_watcher(handler)?,
        })
    }

    pub(crate) fn watch(&mut self, folder: &Path) -> notify::Result<()> {
        self.watcher.watch(folder, RecursiveMode::NonRecursive)
    }

    pub(crate) fn unwatch(&mut self, folder: &Path) -> notify::Result<()> {
        self.watcher.unwatch(folder)
    }
}

#[cfg(target_os = "macos")]
impl FolderWatcher {
    /// A watcher that hands each event that concerns a watched folder, or failure, to `handler` on
    /// `notify`'s thread.
    pub(crate) fn new<F>(mut handler: F) -> notify::Result<Self>
    where
        F: FnMut(notify::Result<Event>) + Send + 'static,
    {
        use shared::MutexExt;

        let folders = Arc::new(Mutex::new(Folders::default()));
        let filter = folders.clone();
        let watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            let kept = match event {
                Ok(event) if !event.need_rescan() && !event.paths.is_empty() => {
                    filter.lock_unpoisoned().keep(event).map(Ok)
                }
                other => Some(other),
            };
            if let Some(event) = kept {
                handler(event);
            }
        })?;
        Ok(Self { watcher, folders })
    }

    pub(crate) fn watch(&mut self, folder: &Path) -> notify::Result<()> {
        use shared::MutexExt;

        let found = anchored::Found::at(folder)?;
        // Anchored before `notify` starts: what it reports from then on is never filtered out.
        // The lock is never held across `notify`, which joins the thread that takes it.
        let anchor = self.folders.lock_unpoisoned().add(folder, found);
        if let Some(anchor) = anchor
            && let Err(error) = self.watcher.watch(&anchor, RecursiveMode::Recursive)
        {
            self.folders.lock_unpoisoned().remove(folder);
            return Err(error);
        }
        Ok(())
    }

    pub(crate) fn unwatch(&mut self, folder: &Path) -> notify::Result<()> {
        use shared::MutexExt;

        let released = self
            .folders
            .lock_unpoisoned()
            .remove(folder)
            .ok_or_else(notify::Error::watch_not_found)?;
        for anchor in released {
            // Already gone when its folder is.
            self.watcher.unwatch(&anchor).ok();
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod anchored {
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    use std::fs;
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use notify::{Event, EventKind};

    /// How long after an anchor starts FSEvents may still report a change from before it.
    const SETTLING: Duration = Duration::from_secs(2);

    /// Most paths remembered for telling a repeat from a change (forgotten all at once past it).
    const REMEMBERED_AT_MOST: usize = 4096;

    /// A folder about to be watched: where it really is (links followed) and its volume.
    pub(super) struct Found {
        real: PathBuf,
        device: u64,
    }

    impl Found {
        pub(super) fn at(folder: &Path) -> notify::Result<Self> {
            let failed = |error| notify::Error::io(error).add_path(folder.to_path_buf());
            let real = dunce::canonicalize(folder).map_err(failed)?;
            let device = fs::metadata(&real).map_err(failed)?.dev();
            Ok(Self { real, device })
        }
    }

    /// What is at a path now: its inode and when its status last changed (seconds, nanoseconds).
    /// `None` when nothing is.
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct Status {
        inode: u64,
        changed: (i64, i64),
    }

    impl Status {
        fn of(path: &Path) -> Option<Self> {
            let metadata = fs::symlink_metadata(path).ok()?;
            Some(Self {
                inode: metadata.ino(),
                changed: (metadata.ctime(), metadata.ctime_nsec()),
            })
        }
    }

    /// A recursive watch: the folder it was asked at, where that really is, and when.
    struct Anchor {
        given: PathBuf,
        real: PathBuf,
        device: u64,
        started: SystemTime,
        started_at: Instant,
    }

    impl Anchor {
        /// What is at a path (reported under this anchor) last changed before the anchor
        /// started, and FSEvents may still be reporting such changes.
        fn predates(&self, status: Option<Status>) -> bool {
            if self.started_at.elapsed() > SETTLING {
                return false;
            }
            let (Some(status), Ok(started)) = (status, self.started.duration_since(UNIX_EPOCH))
            else {
                return false;
            };
            let started = (
                i64::try_from(started.as_secs()).unwrap_or(i64::MAX),
                i64::from(started.subsec_nanos()),
            );
            status.changed < started
        }
    }

    /// The kinds of change a path was reported with while its status stayed the same.
    struct Reported {
        status: Option<Status>,
        kinds: Vec<EventKind>,
    }

    /// The watched folders and the anchors that cover them.
    #[derive(Default)]
    pub(super) struct Folders {
        /// Each watched folder where it really is, with the paths it was watched at (two links
        /// may lead to one folder).
        by_real: BTreeMap<PathBuf, BTreeSet<PathBuf>>,
        /// Where each path watched at really is.
        real_of: HashMap<PathBuf, PathBuf>,
        anchors: Vec<Anchor>,
        /// The paths reported lately, as FSEvents spelled them.
        reported: HashMap<PathBuf, Reported>,
    }

    impl Folders {
        /// Watches `folder`, found at `found`. Returns the path to anchor when no anchor covers
        /// it yet.
        pub(super) fn add(&mut self, folder: &Path, found: Found) -> Option<PathBuf> {
            let covered = self.anchors.iter().any(|anchor| {
                anchor.device == found.device && found.real.starts_with(&anchor.real)
            });
            let anchor = (!covered).then(|| {
                self.anchors.push(Anchor {
                    given: folder.to_path_buf(),
                    real: found.real.clone(),
                    device: found.device,
                    started: SystemTime::now(),
                    started_at: Instant::now(),
                });
                folder.to_path_buf()
            });
            self.by_real
                .entry(found.real.clone())
                .or_default()
                .insert(folder.to_path_buf());
            self.real_of.insert(folder.to_path_buf(), found.real);
            anchor
        }

        /// Stops watching `folder`. Returns the anchors that no longer cover any watched folder
        /// (let go), or `None` when `folder` was not watched.
        pub(super) fn remove(&mut self, folder: &Path) -> Option<Vec<PathBuf>> {
            let real = self.real_of.remove(folder)?;
            if let Some(paths) = self.by_real.get_mut(&real) {
                paths.remove(folder);
                if paths.is_empty() {
                    self.by_real.remove(&real);
                }
            }
            let (released, kept): (Vec<Anchor>, Vec<Anchor>) = std::mem::take(&mut self.anchors)
                .into_iter()
                .partition(|anchor| real.starts_with(&anchor.real) && !self.holds(anchor));
            self.anchors = kept;
            Some(released.into_iter().map(|anchor| anchor.given).collect())
        }

        /// A watched folder is at or under `anchor`.
        fn holds(&self, anchor: &Anchor) -> bool {
            // Paths are ordered by component: what is under a folder follows it.
            self.by_real
                .range(anchor.real.clone()..)
                .next()
                .is_some_and(|(real, _)| real.starts_with(&anchor.real))
        }

        /// `event` with only its paths that a watched folder reports, spelled under the paths
        /// it was watched at; `None` when there is none.
        pub(super) fn keep(&mut self, mut event: Event) -> Option<Event> {
            let mut kept = BTreeSet::new();
            for path in &event.paths {
                self.spell(path, event.kind, &mut kept);
            }
            if kept.is_empty() {
                return None;
            }
            event.paths = kept.into_iter().collect();
            Some(event)
        }

        /// Adds to `kept` each path a watched folder reports `path` at (the folder itself, or an
        /// entry of it), unless the change is older than its anchor or a repeat.
        fn spell(&mut self, path: &Path, kind: EventKind, kept: &mut BTreeSet<PathBuf>) {
            let Some((anchor, real)) = self.locate(path) else {
                return;
            };
            let mut spelled = Vec::new();
            // inotify reports a folder's creation in its parent only.
            if !matches!(kind, EventKind::Create(_))
                && let Some(paths) = self.by_real.get(&real)
            {
                spelled.extend(paths.iter().cloned());
            }
            if let (Some(parent), Some(name)) = (real.parent(), real.file_name())
                && let Some(paths) = self.by_real.get(parent)
            {
                spelled.extend(paths.iter().map(|folder| folder.join(name)));
            }
            if spelled.is_empty() {
                return;
            }
            let status = Status::of(path);
            let predates = anchor.predates(status);
            if predates || self.repeats(path, status, kind) {
                return;
            }
            kept.extend(spelled);
        }

        /// `path` was reported with `kind` already, and what is there has not changed since.
        /// Remembers it otherwise.
        fn repeats(&mut self, path: &Path, status: Option<Status>, kind: EventKind) -> bool {
            if self.reported.len() >= REMEMBERED_AT_MOST && !self.reported.contains_key(path) {
                self.reported.clear();
            }
            let reported = self
                .reported
                .entry(path.to_path_buf())
                .or_insert_with(|| Reported {
                    status,
                    kinds: Vec::new(),
                });
            if reported.status != status {
                reported.status = status;
                reported.kinds.clear();
            }
            if reported.kinds.contains(&kind) {
                return true;
            }
            reported.kinds.push(kind);
            false
        }

        /// The anchor `path` was reported under, and where `path` really is. `notify` spells it
        /// from the path the anchor was asked at, the nearest one; else it is the real one.
        fn locate(&self, path: &Path) -> Option<(&Anchor, PathBuf)> {
            let given = self
                .anchors
                .iter()
                .filter_map(|anchor| {
                    let rest = path.strip_prefix(&anchor.given).ok()?;
                    Some((anchor, rest))
                })
                .max_by_key(|(anchor, _)| anchor.given.components().count());
            if let Some((anchor, rest)) = given {
                return Some((anchor, join(&anchor.real, rest)));
            }
            self.anchors
                .iter()
                .find(|anchor| path.starts_with(&anchor.real))
                .map(|anchor| (anchor, path.to_path_buf()))
        }
    }

    /// `folder/rest`, or `folder` itself when `rest` is empty (`join` would add a `/`).
    fn join(folder: &Path, rest: &Path) -> PathBuf {
        if rest.as_os_str().is_empty() {
            folder.to_path_buf()
        } else {
            folder.join(rest)
        }
    }
}
