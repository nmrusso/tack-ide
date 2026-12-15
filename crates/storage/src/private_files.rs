//! Files and folders only the user can read: folders 0700, files 0600, whatever the umask. What
//! the app keeps may hold what is nobody else's business (run environments, launch options,
//! review comments, project paths, snapshots of pages).

use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

const DIR_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;

/// The folders of the app's data folder whose files are the app's own. They are made at start, so
/// they are private whoever writes in them first. The previews' profiles are the webview's: the
/// private folder around them keeps them.
const FOLDERS: [&str; 3] = ["logs", "preview", "preview/snapshots"];

/// Tries of [`create_own_private_dir`] before giving up.
const MAX_TRIES: u32 = 100;

/// Creates `dir` (and the folders missing above it) private to the user. One that exists is left
/// as it is.
///
/// # Errors
///
/// The folder cannot be created.
pub fn create_private_dir(dir: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(DIR_MODE).create(dir)
}

/// Creates a new private folder in `parent` (a shared one, such as the temp folder), named after
/// `prefix`. One already there is never used: another user could have made it.
///
/// # Errors
///
/// No folder can be created in `parent`.
pub fn create_own_private_dir(parent: &Path, prefix: &str) -> io::Result<PathBuf> {
    let process = std::process::id();
    for n in 0..MAX_TRIES {
        let dir = parent.join(format!("{prefix}-{process}-{n}"));
        match DirBuilder::new().mode(DIR_MODE).create(&dir) {
            Ok(()) => return Ok(dir),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(ErrorKind::AlreadyExists.into())
}

/// Creates the empty file `path`, private to the user, before something that takes no mode
/// (SQLite) writes it. Fails when it exists.
pub(crate) fn create_private_file(path: &Path) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(FILE_MODE)
        .open(path)
        .map(|_| ())
}

/// Makes the app's data folder `app_dir` (created when missing) and what the app keeps in it
/// private to the user: older builds created them with the umask's mode. Links are not
/// followed, except `app_dir` itself (a user may keep it elsewhere).
///
/// # Errors
///
/// The first folder or file that could not be made private; the rest were tried too.
pub fn make_app_data_private(app_dir: &Path) -> io::Result<()> {
    create_private_dir(app_dir)?;
    let mut outcome = make_dir_private(app_dir);
    for folder in FOLDERS {
        let dir = app_dir.join(folder);
        let made = create_private_dir(&dir).and_then(|()| {
            if dir.is_symlink() {
                return Ok(());
            }
            make_dir_private(&dir)
        });
        outcome = outcome.and(made);
    }
    outcome
}

/// `dir` and the files directly in it: the files are tried even when the folder cannot be changed.
fn make_dir_private(dir: &Path) -> io::Result<()> {
    let folder = restrict(dir, DIR_MODE);
    let files = make_files_private(dir);
    folder.and(files)
}

/// Makes every regular file directly in `dir` private to the user.
///
/// # Errors
///
/// `dir` cannot be listed, or the first file that could not be made private; the rest were tried
/// too.
pub fn make_files_private(dir: &Path) -> io::Result<()> {
    let mut outcome = Ok(());
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        // Not through a link: what it leads to is not the app's.
        if entry.file_type()?.is_file() {
            let made = match restrict(&entry.path(), FILE_MODE) {
                // Gone meanwhile (a rotated log, SQLite's own files).
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                made => made,
            };
            outcome = outcome.and(made);
        }
    }
    outcome
}

/// Sets `mode` on `path` unless nobody but the user has access already.
fn restrict(path: &Path, mode: u32) -> io::Result<()> {
    if fs::metadata(path)?.permissions().mode() & 0o077 == 0 {
        return Ok(());
    }
    fs::set_permissions(path, Permissions::from_mode(mode))
}
