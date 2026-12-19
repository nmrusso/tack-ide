//! One app per user: an exclusive lock on `<data dir>/tack-ide/instance.lock`, taken
//! before the database opens and held until the process ends. It backs up
//! `tauri-plugin-single-instance` (which focuses the running app's window instead of starting a
//! second one): two apps on the same `state.db` would each think they own every session.
//!
//! The OS releases the lock when the process dies, so a crash leaves nothing to clean up.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use storage::create_private_dir;

const APP_DIR: &str = "tack-ide";
const LOCK_FILE: &str = "instance.lock";

/// `<data_dir>/tack-ide/instance.lock`.
pub fn lock_path_in(data_dir: &Path) -> PathBuf {
    data_dir.join(APP_DIR).join(LOCK_FILE)
}

/// The lock of the user's data dir; `None` on a platform without one.
pub fn default_lock_path() -> Option<PathBuf> {
    dirs::data_dir().map(|data_dir| lock_path_in(&data_dir))
}

#[derive(Debug, thiserror::Error)]
pub enum InstanceLockError {
    #[error("another Tack IDE is running (it holds {})", .0.display())]
    HeldByAnotherInstance(PathBuf),
    #[error("cannot take the instance lock {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Held for as long as this value lives (managed as app state: until the process ends).
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    /// Takes the lock at `path` (creating its folder, private to the user), or says another instance holds it.
    pub fn acquire(path: &Path) -> Result<Self, InstanceLockError> {
        let io = |source| InstanceLockError::Io {
            path: path.to_path_buf(),
            source,
        };
        if let Some(parent) = path.parent() {
            create_private_dir(parent).map_err(io)?;
        }
        let mut options = OpenOptions::new();
        options.create(true).truncate(false).write(true);
        // Private to the user (on Windows, the data folder's access list is the user's).
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path).map_err(io)?;
        lock(&file, path)?;
        // Who holds it, for whoever looks (informative only: the lock is what counts).
        file.set_len(0).map_err(io)?;
        writeln!(file, "{}", std::process::id()).map_err(io)?;
        Ok(Self { _file: file })
    }

    /// Takes the lock at `path` if that file exists, without creating or rewriting it (another
    /// build's lock, e.g. the one `legacy_data` must find free); `None` when there is no file.
    pub fn acquire_existing(path: &Path) -> Result<Option<Self>, InstanceLockError> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(source) => {
                return Err(InstanceLockError::Io {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };
        lock(&file, path)?;
        Ok(Some(Self { _file: file }))
    }
}

/// The exclusive lock on `file` (at `path`), or who holds it.
fn lock(file: &File, path: &Path) -> Result<(), InstanceLockError> {
    match file.try_lock() {
        Ok(()) => Ok(()),
        Err(TryLockError::WouldBlock) => {
            Err(InstanceLockError::HeldByAnotherInstance(path.to_path_buf()))
        }
        Err(TryLockError::Error(source)) => Err(InstanceLockError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}
