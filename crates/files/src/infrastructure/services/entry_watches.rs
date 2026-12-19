use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use notify::ErrorKind;
use shared::MutexExt;

use crate::domain::types::watch_limits::WatchLimits;
use crate::infrastructure::services::folder_watcher::SharedWatcher;

/// Never watched: what changes in it is not reported either (`ChangedPaths`).
const GIT_DIR: &str = ".git";

/// The watches on the followed entries of one root: each folder under them watched without
/// recursion, symlinks followed, within `WatchLimits`. The watcher it is given every time is the
/// root's, which also watches the root itself.
///
/// - Under one entry a folder is watched at one path only, however many links lead to it (so a
///   loop ends). Two entries leading to the same folder are told about it at both paths; the
///   kernel still holds one watch.
/// - A link counts as a way out of the root's own folders, except an entry that is itself a link
///   to a folder of the root (a project may keep its documents elsewhere in itself).
/// - The root's own folders come first, then the links, each level by level: at a limit, what is
///   left out is the deepest.
pub(crate) struct EntryWatches {
    root: PathBuf,
    /// `root` with every link followed: what `fs::canonicalize` gives under it.
    real_root: PathBuf,
    limits: WatchLimits,
    state: Mutex<State>,
}

struct State {
    entries: BTreeSet<OsString>,
    watched: BTreeMap<PathBuf, Watched>,
    /// The folders `watched` holds, by the entry they are under.
    seen: HashSet<(OsString, FolderId)>,
    /// The ones of `seen` met at another path of the same entry, left out there.
    met_again: HashSet<(OsString, FolderId)>,
    own: usize,
    linked: usize,
    /// A limit was reached and logged.
    told_full: bool,
}

/// Which folder a path leads to, whatever links it goes through: its device and inode.
#[cfg(unix)]
#[derive(Clone, PartialEq, Eq, Hash)]
struct FolderId {
    device: u64,
    inode: u64,
}

/// Which folder a path leads to, whatever links it goes through: its real path (Windows tells a
/// file's index only to unstable or `unsafe` code).
#[cfg(not(unix))]
#[derive(Clone, PartialEq, Eq, Hash)]
struct FolderId {
    real_path: PathBuf,
}

impl FolderId {
    /// The folder at `path`; `None` when it is not one.
    #[cfg(unix)]
    fn of(path: &Path) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        let metadata = fs::metadata(path).ok().filter(fs::Metadata::is_dir)?;
        Some(Self {
            device: metadata.dev(),
            inode: metadata.ino(),
        })
    }

    /// The folder at `path`; `None` when it is not one.
    #[cfg(not(unix))]
    fn of(path: &Path) -> Option<Self> {
        let real_path = dunce::canonicalize(path).ok()?;
        real_path.is_dir().then_some(Self { real_path })
    }
}

/// A watched folder.
struct Watched {
    id: FolderId,
    /// Levels of folders still watched from it on, itself included.
    levels: usize,
    /// Reached through a symlink.
    linked: bool,
}

/// A folder to watch.
struct Folder {
    path: PathBuf,
    levels: usize,
    linked: bool,
}

impl EntryWatches {
    pub(crate) fn new(root: &Path, entries: BTreeSet<OsString>, limits: WatchLimits) -> Self {
        Self {
            root: root.to_path_buf(),
            real_root: dunce::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()),
            limits,
            state: Mutex::new(State {
                entries,
                watched: BTreeMap::new(),
                seen: HashSet::new(),
                met_again: HashSet::new(),
                own: 0,
                linked: 0,
                told_full: false,
            }),
        }
    }

    /// Watches every entry. Returns how many folders could not be watched (the inotify limit, a
    /// folder removed meanwhile).
    pub(crate) fn start(&self, watcher: &SharedWatcher) -> usize {
        let mut state = self.state.lock_unpoisoned();
        let entries = state.entries.clone();
        self.rearrange(
            &mut state,
            watcher,
            &BTreeSet::new(),
            entries.iter().map(|entry| self.root.join(entry)),
            &mut |_| {},
        )
    }

    /// Follows `wanted` instead of the entries followed so far; the watches of the entries kept
    /// are not touched.
    pub(crate) fn change(&self, watcher: &SharedWatcher, wanted: BTreeSet<OsString>) {
        let mut state = self.state.lock_unpoisoned();
        let gone: Vec<OsString> = state.entries.difference(&wanted).cloned().collect();
        let added: Vec<OsString> = wanted.difference(&state.entries).cloned().collect();
        state.entries = wanted;
        let mut before = BTreeSet::new();
        for entry in &gone {
            self.forget(&mut state, &self.root.join(entry), &mut before);
        }
        state.met_again.retain(|(entry, _)| !gone.contains(entry));
        self.rearrange(
            &mut state,
            watcher,
            &before,
            added.iter().map(|entry| self.root.join(entry)),
            &mut |_| {},
        );
    }

    /// Something appeared, went away or was replaced at each of `changed`: what was watched
    /// there is let go, and the folders there now are watched. `found` is told what newly watched
    /// folders already hold: it was created before they were watched, so nothing reported it.
    pub(crate) fn refresh(
        &self,
        watcher: &SharedWatcher,
        changed: &BTreeSet<PathBuf>,
        found: &mut dyn FnMut(&Path),
    ) {
        if changed.is_empty() {
            return;
        }
        let mut state = self.state.lock_unpoisoned();
        let mut before = BTreeSet::new();
        let mut again = BTreeSet::new();
        for path in changed {
            again.extend(self.forget(&mut state, path, &mut before));
        }
        // A folder let go was also reachable at another path: its entry is looked at whole.
        for entry in &again {
            self.forget(&mut state, &self.root.join(entry), &mut before);
        }
        state.met_again.retain(|(entry, _)| !again.contains(entry));
        let starts = again
            .iter()
            .map(|entry| self.root.join(entry))
            .chain(changed.iter().cloned());
        self.rearrange(&mut state, watcher, &before, starts, found);
    }

    /// Watches the folders at and under `starts`, then lets go of the ones of `before` (watched
    /// until now) that are not watched any more: one that stays never misses a change.
    fn rearrange(
        &self,
        state: &mut State,
        watcher: &SharedWatcher,
        before: &BTreeSet<PathBuf>,
        starts: impl Iterator<Item = PathBuf>,
        found: &mut dyn FnMut(&Path),
    ) -> usize {
        let mut walk = Walk {
            watches: self,
            state,
            watcher,
            before,
            found,
            to_list: VecDeque::new(),
            links: VecDeque::new(),
            failed: 0,
            exhausted: false,
        };
        for path in starts {
            walk.start_at(&path);
        }
        walk.run();
        let failed = walk.failed;
        for path in before {
            if !state.watched.contains_key(path) {
                // Already gone when the folder itself is.
                watcher.lock_unpoisoned().unwatch(path).ok();
            }
        }
        failed
    }

    /// Takes the folders watched at and under `path` out of `state`, into `before`. Returns the
    /// entries that led to one of them at another path too.
    fn forget(
        &self,
        state: &mut State,
        path: &Path,
        before: &mut BTreeSet<PathBuf>,
    ) -> BTreeSet<OsString> {
        let mut again = BTreeSet::new();
        if path == self.root {
            return again;
        }
        // Paths are ordered by component: what is under `path` follows it.
        let gone: Vec<PathBuf> = state
            .watched
            .range(path.to_path_buf()..)
            .map(|(watched, _)| watched)
            .take_while(|watched| watched.starts_with(path))
            .cloned()
            .collect();
        for path in gone {
            let (Some(watched), Some(entry)) = (state.watched.remove(&path), self.entry_of(&path))
            else {
                continue;
            };
            *state.count(watched.linked) -= 1;
            let key = (entry.to_owned(), watched.id.clone());
            state.seen.remove(&key);
            if state.met_again.contains(&key) {
                again.insert(key.0);
            }
            before.insert(path);
        }
        again
    }

    /// The entry of the root `path` is at or under.
    fn entry_of<'a>(&self, path: &'a Path) -> Option<&'a OsStr> {
        path.strip_prefix(&self.root)
            .ok()?
            .components()
            .next()
            .map(Component::as_os_str)
    }
}

impl State {
    /// How many folders are watched, reached through a symlink or not.
    fn count(&mut self, linked: bool) -> &mut usize {
        if linked {
            &mut self.linked
        } else {
            &mut self.own
        }
    }
}

/// One pass over the disk, adding watches.
struct Walk<'a> {
    watches: &'a EntryWatches,
    state: &'a mut State,
    watcher: &'a SharedWatcher,
    /// Watched when the pass started: what they hold is not news.
    before: &'a BTreeSet<PathBuf>,
    found: &'a mut dyn FnMut(&Path),
    /// Watched folders whose own folders are still to be looked at.
    to_list: VecDeque<Folder>,
    /// Links met in the root's own folders, for when those are done.
    links: VecDeque<Folder>,
    failed: usize,
    /// The user has no watches left: going on would fail at every folder.
    exhausted: bool,
}

impl Walk<'_> {
    /// Begins at `path` when it is a followed entry, or directly in a watched folder.
    fn start_at(&mut self, path: &Path) {
        let Some(parent) = path.parent() else { return };
        let (levels, linked) = if parent == self.watches.root {
            let followed = path
                .file_name()
                .is_some_and(|name| self.state.entries.contains(name));
            if !followed {
                return;
            }
            (self.watches.limits.depth, false)
        } else if let Some(parent) = self.state.watched.get(parent) {
            (parent.levels.saturating_sub(1), parent.linked)
        } else {
            return;
        };
        let Ok(metadata) = fs::symlink_metadata(path) else {
            return;
        };
        let path = path.to_path_buf();
        if parent == self.watches.root && self.is_inside_the_root(&path) {
            self.add(Folder {
                path,
                levels,
                linked: false,
            });
        } else {
            self.meet(path, metadata.file_type(), levels, linked);
        }
    }

    /// An entry that is, or leads to, a folder of the root: one of its own, whatever its size.
    fn is_inside_the_root(&self, entry: &Path) -> bool {
        dunce::canonicalize(entry).is_ok_and(|folder| folder.starts_with(&self.watches.real_root))
    }

    fn run(&mut self) {
        self.list_all();
        for link in std::mem::take(&mut self.links) {
            self.add(link);
        }
        self.list_all();
    }

    /// Level by level, from the folders already added.
    fn list_all(&mut self) {
        while let Some(folder) = self.to_list.pop_front() {
            let Ok(children) = fs::read_dir(&folder.path) else {
                continue;
            };
            let news = !self.before.contains(&folder.path);
            for child in children.filter_map(Result::ok) {
                let path = child.path();
                if news {
                    (self.found)(&path);
                }
                if let Ok(kind) = child.file_type() {
                    self.meet(path, kind, folder.levels - 1, folder.linked);
                }
            }
        }
    }

    /// What is at `path`, with `levels` left for it, under a folder that is `linked` or not.
    fn meet(&mut self, path: PathBuf, kind: fs::FileType, levels: usize, linked: bool) {
        let is_link = kind.is_symlink();
        if levels == 0 || !(kind.is_dir() || is_link) || path.file_name() == Some(GIT_DIR.as_ref())
        {
            return;
        }
        if !is_link || linked {
            self.add(Folder {
                path,
                levels,
                linked,
            });
        } else if path.is_dir() {
            if self.links.len() < self.watches.limits.linked_folders {
                self.links.push_back(Folder {
                    path,
                    levels: levels.min(self.watches.limits.linked_depth),
                    linked: true,
                });
            } else {
                self.full();
            }
        }
    }

    /// Watches `folder`, unless it is not one, is watched already or there is no room.
    fn add(&mut self, folder: Folder) {
        if self.exhausted || self.state.watched.contains_key(&folder.path) {
            return;
        }
        let Some(entry) = self.watches.entry_of(&folder.path) else {
            return;
        };
        let Some(id) = FolderId::of(&folder.path) else {
            return;
        };
        let key = (entry.to_owned(), id.clone());
        if self.state.seen.contains(&key) {
            self.state.met_again.insert(key);
            return;
        }
        let limit = if folder.linked {
            self.watches.limits.linked_folders
        } else {
            self.watches.limits.folders
        };
        if *self.state.count(folder.linked) >= limit {
            self.full();
            return;
        }
        let watched = self.watcher.lock_unpoisoned().watch(&folder.path);
        if let Err(error) = watched {
            tracing::debug!(folder = %folder.path.display(), %error, "folder not watched");
            self.failed += 1;
            self.exhausted = matches!(error.kind, ErrorKind::MaxFilesWatch);
            return;
        }
        *self.state.count(folder.linked) += 1;
        self.state.seen.insert(key);
        self.state.watched.insert(
            folder.path.clone(),
            Watched {
                id,
                levels: folder.levels,
                linked: folder.linked,
            },
        );
        self.to_list.push_back(folder);
    }

    /// A folder is left out for lack of room: said once per root.
    fn full(&mut self) {
        if !self.state.told_full {
            self.state.told_full = true;
            tracing::warn!(
                root = %self.watches.root.display(),
                own = self.state.own,
                linked = self.state.linked,
                "too many folders to follow: the rest are not watched"
            );
        }
    }
}
