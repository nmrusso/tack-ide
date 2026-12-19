use std::collections::{BTreeSet, HashMap};
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use shared::{DebounceWindows, Debouncer, MutexExt, PathAlias};

use crate::application::ports::git_state_listener::GitStateListener;
use crate::application::ports::git_state_watcher::GitStateWatcher;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::git_location::GitLocation;
use crate::domain::types::refresh_reason::RefreshReason;

/// A `.git` file names one folder: a larger one is not read.
const MAX_DOT_GIT_BYTES: u64 = 4 * 1024;

/// `GitStateWatcher` with `notify` (inotify on Linux). Per worktree: its own git dir without
/// recursion (`index`, `HEAD`; for a linked worktree that is `<common>/worktrees/<name>`), the
/// common git dir without recursion (`packed-refs`) and `<common>/refs` recursively. Links are not
/// followed, `refs` itself included: a tree elsewhere is not the repository's. Lock files,
/// objects and logs are ignored. Git events and the working-tree changes it is told about are
/// coalesced per worktree (`Debouncer`, by the windows it is built with): reported once nothing
/// happened for `quiet`, or after `max_delay` of steady activity.
pub(crate) struct NotifyGitStateWatcher {
    worktrees: Mutex<HashMap<PathBuf, Followed>>,
    windows: DebounceWindows,
}

/// One watched worktree. Dropping it stops the debouncer first (waiting for a report under
/// way), then the watcher.
struct Followed {
    debouncer: Debouncer<Signal>,
    _watcher: RecommendedWatcher,
}

/// What reaches a worktree's debouncer.
enum Signal {
    Disk(notify::Result<Event>),
    WorkingTree,
}

impl NotifyGitStateWatcher {
    pub(crate) fn new(windows: DebounceWindows) -> Self {
        Self {
            worktrees: Mutex::new(HashMap::new()),
            windows,
        }
    }
}

impl GitStateWatcher for NotifyGitStateWatcher {
    fn watch(
        &self,
        location: &GitLocation,
        listener: Arc<dyn GitStateListener>,
    ) -> Result<(), ChangesError> {
        let failed = |path: &Path, reason: String| ChangesError::Watch {
            path: path.display().to_string(),
            reason,
        };
        let git_dir =
            git_dir_of(&location.root).map_err(|reason| failed(&location.root, reason))?;
        let common = location.repository.clone();
        let follower = Follower {
            location: location.clone(),
            files: GitFiles {
                git_dir: git_dir.clone(),
                common: PathAlias::new(
                    &common,
                    dunce::canonicalize(&common).unwrap_or_else(|_| common.clone()),
                ),
            },
            listener,
        };
        let debouncer = Debouncer::start("tack-changes-watch", self.windows, move |signals| {
            follower.report(signals);
        })
        .map_err(|error| failed(&location.root, error.to_string()))?;
        let disk = debouncer.input();
        let mut watcher = RecommendedWatcher::new(
            move |event| {
                // Refused only once the watch is dropped: nothing to do then.
                disk.send(Signal::Disk(event));
            },
            Config::default().with_follow_symlinks(false),
        )
        .map_err(|error| failed(&git_dir, error.to_string()))?;
        watcher
            .watch(&git_dir, RecursiveMode::NonRecursive)
            .map_err(|error| failed(&git_dir, error.to_string()))?;
        if common != git_dir {
            watcher
                .watch(&common, RecursiveMode::NonRecursive)
                .map_err(|error| failed(&common, error.to_string()))?;
        }
        let refs = common.join("refs");
        if refs.is_symlink() {
            tracing::warn!(path = %refs.display(), "refs not watched: they are a link");
        } else {
            watcher
                .watch(&refs, RecursiveMode::Recursive)
                .map_err(|error| failed(&refs, error.to_string()))?;
        }
        let replaced = self.worktrees.lock_unpoisoned().insert(
            location.root.clone(),
            Followed {
                debouncer,
                _watcher: watcher,
            },
        );
        // Dropped unlocked: it waits for a report under way.
        drop(replaced);
        Ok(())
    }

    fn unwatch(&self, root: &Path) {
        let removed = self.worktrees.lock_unpoisoned().remove(root);
        // Dropped unlocked: it waits for a report under way.
        drop(removed);
    }

    fn working_tree_changed(&self, root: &Path) {
        if let Some(followed) = self.worktrees.lock_unpoisoned().get(root) {
            followed.debouncer.input().send(Signal::WorkingTree);
        }
    }
}

/// The git dir of the worktree at `root`: `<root>/.git` when it is a folder, else the folder its
/// `gitdir:` line names (a linked worktree's `.git` file, read by `read_dot_git`).
fn git_dir_of(root: &Path) -> Result<PathBuf, String> {
    let dot_git = root.join(".git");
    let metadata = fs::metadata(&dot_git).map_err(|error| error.to_string())?;
    let git_dir = if metadata.is_dir() {
        dot_git
    } else {
        let text = read_dot_git(&dot_git).map_err(|error| error.to_string())?;
        let named = text
            .lines()
            .find_map(|line| line.strip_prefix("gitdir:"))
            .map(str::trim)
            .ok_or_else(|| "`.git` names no gitdir".to_owned())?;
        root.join(named)
    };
    dunce::canonicalize(&git_dir).map_err(|error| error.to_string())
}

/// The text of the `.git` file at `path`, which the repository's owner wrote: only a regular file
/// (not a link, a device or a FIFO, which is not waited for) of `MAX_DOT_GIT_BYTES` at most.
fn read_dot_git(path: &Path) -> io::Result<String> {
    let refused = |why: &str| Err(io::Error::new(ErrorKind::InvalidInput, why));
    // Looked at before opening: opening a device may do something by itself.
    if !fs::symlink_metadata(path)?.is_file() {
        return refused("`.git` is not a regular file");
    }
    let mut options = OpenOptions::new();
    options.read(true);
    // Not waiting for a FIFO, nor following a link, put there meanwhile.
    #[cfg(unix)]
    {
        use rustix::fs::OFlags;
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags((OFlags::NONBLOCK | OFlags::NOFOLLOW).bits().cast_signed());
    }
    // A link put there meanwhile is opened as itself (Windows has no FIFOs).
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    // And what was opened, in case it was replaced meanwhile.
    if !file.metadata()?.is_file() {
        return refused("`.git` is not a regular file");
    }
    let mut text = String::new();
    let read = file.take(MAX_DOT_GIT_BYTES + 1).read_to_string(&mut text)?;
    if read as u64 > MAX_DOT_GIT_BYTES {
        return refused("`.git` is too large to name a folder");
    }
    Ok(text)
}

/// The files whose changes mean a worktree's changes may be different.
struct GitFiles {
    /// Its own git dir (`index`, `HEAD`).
    git_dir: PathBuf,
    /// The repository's common git dir (`refs/`, `packed-refs`), as given and as the watcher
    /// may report it (links followed: FSEvents on macOS).
    common: PathAlias,
}

impl GitFiles {
    /// Why a change of `path` matters; `None` when it does not (locks, logs, objects, another
    /// worktree's files).
    fn reason(&self, path: &Path) -> Option<RefreshReason> {
        if path
            .extension()
            .is_some_and(|extension| extension == "lock")
        {
            return None;
        }
        if path == self.git_dir.join("index") {
            return Some(RefreshReason::Index);
        }
        if path == self.git_dir.join("HEAD") {
            return Some(RefreshReason::Head);
        }
        let in_common = self.common.to_given(path);
        let common = self.common.given();
        if in_common == common.join("packed-refs") || in_common.starts_with(common.join("refs")) {
            return Some(RefreshReason::Refs);
        }
        None
    }
}

/// Turns one worktree's bursts of signals into reports.
struct Follower {
    location: GitLocation,
    files: GitFiles,
    listener: Arc<dyn GitStateListener>,
}

impl Follower {
    /// One burst: reported with its reasons, unless none matters.
    fn report(&self, signals: Vec<Signal>) {
        let mut reasons = BTreeSet::new();
        for signal in signals {
            self.collect(signal, &mut reasons);
        }
        if !reasons.is_empty() {
            let reasons: Vec<RefreshReason> = reasons.into_iter().collect();
            self.listener.git_state_changed(&self.location, &reasons);
        }
    }

    fn collect(&self, signal: Signal, reasons: &mut BTreeSet<RefreshReason>) {
        let event = match signal {
            Signal::WorkingTree => {
                reasons.insert(RefreshReason::WorkingTree);
                return;
            }
            Signal::Disk(Ok(event)) => event,
            Signal::Disk(Err(error)) => {
                tracing::warn!(%error, root = %self.location.root.display(), "git state watch error");
                return;
            }
        };
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        reasons.extend(
            event
                .paths
                .iter()
                .filter_map(|path| self.files.reason(path)),
        );
    }
}
