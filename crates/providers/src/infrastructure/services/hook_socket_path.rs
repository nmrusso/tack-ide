//! Where the hook socket lives and how its directory is made private.
//!
//! `tack-hook` resolves the same default when `TACK_HOOK_SOCKET` is not set (keep both in
//! sync: `apps/tack-hook/src/main.rs`).

use std::ffi::OsStr;
use std::fs::{self, DirBuilder};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use nix::unistd::getuid;

const DIR: &str = "tack-ide";
const FILE: &str = "hooks.sock";

/// `$XDG_RUNTIME_DIR/tack-ide/hooks.sock`; without a usable (absolute)
/// `XDG_RUNTIME_DIR`, `/tmp/tack-ide-<uid>/hooks.sock`.
pub(crate) fn resolve(xdg_runtime_dir: Option<&OsStr>) -> PathBuf {
    match xdg_runtime_dir
        .map(Path::new)
        .filter(|dir| dir.is_absolute())
    {
        Some(runtime) => runtime.join(DIR).join(FILE),
        None => PathBuf::from("/tmp")
            .join(format!("{}-{}", DIR, getuid()))
            .join(FILE),
    }
}

/// Creates `dir` (mode 0700) if missing; refuses one that is not a directory or belongs to
/// another user (e.g. planted in `/tmp`), and closes one that others can enter.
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
