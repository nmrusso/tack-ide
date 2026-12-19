//! Upgrading from the old name (TECHNICAL.md §6.1): the first start of this build moves what the
//! old build kept under its name — its data folder (database, instance lock, logs, preview
//! profiles, cached login environment) and its webview's folders (local storage: the UI's
//! preferences) — to the new names, so the user keeps everything.
//!
//! It runs first in `run`, before anything opens those folders: the log file, the instance lock,
//! the database, and the main window's webview (Tauri creates its folder when it builds the
//! configured windows, before `setup`).
//!
//! - **One-way, all or nothing, never merged**: each folder is moved with one `rename` (same file
//!   system, atomic). An old folder whose new one exists already is left alone (the new one is
//!   used). A move across file systems is not copied: the user is asked to move it.
//! - **Not while the old build runs**: its instance lock is taken first (released once moved, so
//!   the app takes its own on the same file); held, nothing moves. On Windows it is released
//!   before the moves (a folder holding an open file cannot be renamed there, which also refuses
//!   the move should the old build start meanwhile).
//! - A move refused or failed fails the start (`run`: no file under the new names, the failed
//!   setup path), and the old folders stay as they were for the next start.
//!
//! The old names live only here.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::instance_lock::{InstanceLock, InstanceLockError};

/// The old build's display name, in the messages that ask the user to close it.
const OLD_PRODUCT_NAME: &str = "AI Sessions IDE";

/// The old build's data folder in the data dir (`~/.local/share/ai-sessions-ide`): `state.db`,
/// `instance.lock`, `logs/` (its files keep their old `ai-sessions-ide.` prefix once moved),
/// `preview/` and `login-environment.json`.
const OLD_APP_DIR: &str = "ai-sessions-ide";

/// The app's data folder in the data dir (as in `instance_lock`, `logging` and `storage`).
const APP_DIR: &str = "tack-ide";

/// The old build's instance lock, in its data folder.
const OLD_LOCK_FILE: &str = "instance.lock";

/// The old build's bundle identifier. Tauri on Linux gives the webview
/// `<local data dir>/<identifier>` (WebKitGTK keeps its local storage, IndexedDB and cache
/// there); `<cache dir>/<identifier>` is covered as well, for whatever used it.
const OLD_IDENTIFIER: &str = "dev.aisessionsides.desktop";

/// The bundle identifier (`tauri.conf.json` → `identifier`): names the webview's folders.
pub const IDENTIFIER: &str = "io.github.nmrusso.tack-ide";

/// The user's base dirs the folders live in (injected: tests use scratch folders).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseDirs {
    /// The data dir (`~/.local/share`): the app's data folder.
    pub data: PathBuf,
    /// The local data dir (`~/.local/share` on Linux): the webview's data folder.
    pub local_data: PathBuf,
    /// The cache dir (`~/.cache`).
    pub cache: PathBuf,
}

impl BaseDirs {
    /// The user's (`dirs`); `None` on a platform without them.
    pub fn of_user() -> Option<Self> {
        Some(Self {
            data: dirs::data_dir()?,
            local_data: dirs::data_local_dir()?,
            cache: dirs::cache_dir()?,
        })
    }
}

/// A folder the old build had, in the order they are moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyFolder {
    /// `<data>/ai-sessions-ide` → `<data>/tack-ide`.
    AppData,
    /// `<local data>/<old identifier>` → `<local data>/<identifier>`.
    WebviewData,
    /// `<cache>/<old identifier>` → `<cache>/<identifier>`.
    WebviewCache,
}

/// What happened to an old folder that exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderOutcome {
    /// Moved to its new name.
    Moved {
        folder: LegacyFolder,
        from: PathBuf,
        to: PathBuf,
    },
    /// Its new one exists already: the new one is used, the old one left as it was.
    BothKept {
        folder: LegacyFolder,
        old: PathBuf,
        new: PathBuf,
    },
}

/// Why the old folders could not be moved; the start fails with it.
#[derive(Debug, thiserror::Error)]
pub enum LegacyDataError {
    #[error(
        "the old {} is still running (it holds {}): close it, then start Tack IDE again; nothing was moved",
        OLD_PRODUCT_NAME,
        .0.display()
    )]
    OldAppRunning(PathBuf),
    #[error(
        "cannot tell whether the old {} is running ({}): {source}; nothing was moved",
        OLD_PRODUCT_NAME,
        path.display()
    )]
    OldLockUnreadable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(
        "cannot move {} to {}: they are on different file systems; move it there yourself, then start Tack IDE again (it was left as it was)",
        from.display(),
        to.display()
    )]
    CrossDevice { from: PathBuf, to: PathBuf },
    #[error(
        "cannot move {} to {}: {source} (it was left as it was)",
        from.display(),
        to.display()
    )]
    Move {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// The outcome of a migration: what happened to each old folder that exists, and the error that
/// stopped it, if any (the folders before it were moved, the rest left).
#[derive(Debug, Default)]
pub struct LegacyDataReport {
    outcomes: Vec<FolderOutcome>,
    error: Option<LegacyDataError>,
}

impl LegacyDataReport {
    pub fn outcomes(&self) -> &[FolderOutcome] {
        &self.outcomes
    }

    pub fn error(&self) -> Option<&LegacyDataError> {
        self.error.as_ref()
    }

    /// The start must fail: nothing may be written under the new names, so the next start can
    /// still move what is left.
    pub fn is_failed(&self) -> bool {
        self.error.is_some()
    }

    /// Logs every outcome (once logging is up).
    pub fn log(&self) {
        for outcome in &self.outcomes {
            match outcome {
                FolderOutcome::Moved { folder, from, to } => tracing::info!(
                    ?folder,
                    from = %from.display(),
                    to = %to.display(),
                    "moved the old build's folder to the new name"
                ),
                FolderOutcome::BothKept { folder, old, new } => tracing::warn!(
                    ?folder,
                    old = %old.display(),
                    new = %new.display(),
                    "the old build's folder is left as it was: the new one exists and is used"
                ),
            }
        }
        if let Some(error) = &self.error {
            tracing::error!(%error, "the old build's folders were not moved");
        }
    }

    pub fn into_error(self) -> Option<LegacyDataError> {
        self.error
    }
}

/// How a folder is moved: `fs::rename` (tests inject failures).
pub type Rename = fn(&Path, &Path) -> io::Result<()>;

/// Moves the old build's folders under `BaseDirs` to the new names.
#[derive(Debug, Clone)]
pub struct LegacyDataMigration {
    base: BaseDirs,
    rename: Rename,
}

impl LegacyDataMigration {
    pub fn new(base: BaseDirs) -> Self {
        Self {
            base,
            rename: |from, to| fs::rename(from, to),
        }
    }

    /// Moves with `rename` instead of `fs::rename`.
    #[must_use]
    pub fn renaming_with(self, rename: Rename) -> Self {
        Self { rename, ..self }
    }

    /// Each old folder that exists alone is moved, in `LegacyFolder` order, while the old build's
    /// lock is held by this process; one that has a new one is left. The first failure stops it.
    pub fn run(&self) -> LegacyDataReport {
        let mut report = LegacyDataReport::default();
        let mut to_move = Vec::new();
        for (folder, old, new) in self.folders() {
            match (is_present(&old), is_present(&new)) {
                (false, _) => {}
                (true, true) => report
                    .outcomes
                    .push(FolderOutcome::BothKept { folder, old, new }),
                (true, false) => to_move.push((folder, old, new)),
            }
        }
        if to_move.is_empty() {
            return report;
        }
        // Held until the moves are done: the old build cannot start meanwhile. Windows cannot
        // rename a folder that holds an open file, so there it is let go first: an old build
        // that starts meanwhile holds its files open, and the move is refused then.
        let mut old_lock = match self.take_old_lock() {
            Ok(lock) => lock,
            Err(error) => {
                report.error = Some(error);
                return report;
            }
        };
        if cfg!(windows) {
            drop(old_lock.take());
        }
        for (folder, from, to) in to_move {
            if let Err(error) = self.move_folder(&from, &to) {
                report.error = Some(error);
                break;
            }
            report
                .outcomes
                .push(FolderOutcome::Moved { folder, from, to });
        }
        drop(old_lock);
        report
    }

    fn folders(&self) -> [(LegacyFolder, PathBuf, PathBuf); 3] {
        let BaseDirs {
            data,
            local_data,
            cache,
        } = &self.base;
        [
            (
                LegacyFolder::AppData,
                data.join(OLD_APP_DIR),
                data.join(APP_DIR),
            ),
            (
                LegacyFolder::WebviewData,
                local_data.join(OLD_IDENTIFIER),
                local_data.join(IDENTIFIER),
            ),
            (
                LegacyFolder::WebviewCache,
                cache.join(OLD_IDENTIFIER),
                cache.join(IDENTIFIER),
            ),
        ]
    }

    /// The old build's lock, taken (`None` when it has none: no data folder, or a build older
    /// than the lock), or why it cannot be.
    fn take_old_lock(&self) -> Result<Option<InstanceLock>, LegacyDataError> {
        let path = self.base.data.join(OLD_APP_DIR).join(OLD_LOCK_FILE);
        InstanceLock::acquire_existing(&path).map_err(|error| match error {
            InstanceLockError::HeldByAnotherInstance(path) => LegacyDataError::OldAppRunning(path),
            InstanceLockError::Io { path, source } => {
                LegacyDataError::OldLockUnreadable { path, source }
            }
        })
    }

    fn move_folder(&self, from: &Path, to: &Path) -> Result<(), LegacyDataError> {
        (self.rename)(from, to).map_err(|source| {
            if source.kind() == ErrorKind::CrossesDevices {
                LegacyDataError::CrossDevice {
                    from: from.to_path_buf(),
                    to: to.to_path_buf(),
                }
            } else {
                LegacyDataError::Move {
                    from: from.to_path_buf(),
                    to: to.to_path_buf(),
                    source,
                }
            }
        })
    }
}

/// Something is at `path` (a dangling link or an unreadable entry included: never replaced).
fn is_present(path: &Path) -> bool {
    !matches!(fs::symlink_metadata(path), Err(error) if error.kind() == ErrorKind::NotFound)
}

/// The user's old folders moved (`BaseDirs::of_user`); nothing on a platform without base dirs.
pub fn migrate_user_data() -> LegacyDataReport {
    BaseDirs::of_user()
        .map(|base| LegacyDataMigration::new(base).run())
        .unwrap_or_default()
}
