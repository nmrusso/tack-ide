//! Where the hook socket lives and how its directory is made private.
//!
//! Unix: `tack-hook` resolves the same default when `TACK_HOOK_SOCKET` is not set (keep both in
//! sync: `apps/tack-hook/src/main.rs`). Windows: a named pipe with a name of its own each time
//! the app starts, which `tack-hook` only learns from `TACK_HOOK_SOCKET`.

#[cfg(unix)]
use std::ffi::OsStr;
#[cfg(unix)]
use std::fs::{self, DirBuilder};
#[cfg(unix)]
use std::io::{self, ErrorKind};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;

#[cfg(unix)]
use nix::unistd::getuid;

#[cfg(unix)]
const DIR: &str = "tack-ide";
#[cfg(unix)]
const FILE: &str = "hooks.sock";

/// `\\.\pipe\tack-ide-hooks-<random>`: a pipe name nobody can guess, so no other process (of
/// another user above all) can take it first to keep the app from listening.
#[cfg(windows)]
pub(crate) fn fresh_pipe() -> PathBuf {
    PathBuf::from(format!(
        r"\\.\pipe\tack-ide-hooks-{}",
        uuid::Uuid::new_v4().simple()
    ))
}

/// `$XDG_RUNTIME_DIR/tack-ide/hooks.sock`; without a usable (absolute)
/// `XDG_RUNTIME_DIR`, `/tmp/tack-ide-<uid>/hooks.sock`.
#[cfg(unix)]
pub(crate) fn resolve(xdg_runtime_dir: Option<&OsStr>) -> PathBuf {
    match xdg_runtime_dir
        .map(Path::new)
        .filter(|dir| dir.is_absolute())
    {
        Some(runtime) => runtime.join(DIR).join(FILE),
        None => fallback_dir().join(FILE),
    }
}

#[cfg(unix)]
fn fallback_dir() -> PathBuf {
    PathBuf::from("/tmp").join(format!("{}-{}", DIR, getuid()))
}

/// Creates `dir` (mode 0700) if missing; refuses one that is not a directory or belongs to
/// another user (e.g. planted in `/tmp`), and closes one that others can enter.
#[cfg(unix)]
pub(crate) fn prepare_dir(dir: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    let metadata = fs::symlink_metadata(dir)?;
    if !metadata.is_dir() {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!("{} is not a directory", dir.display()),
        ));
    }
    if metadata.uid() != getuid().as_raw() {
        return Err(io::Error::new(
            ErrorKind::PermissionDenied,
            format!("{} belongs to another user", dir.display()),
        ));
    }
    if metadata.mode() & 0o077 != 0 {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}
