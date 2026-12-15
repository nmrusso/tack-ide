//! Where the `info/exclude` of a working tree is, through the pointer files of a linked
//! worktree: `.git` (`gitdir: <git folder>`) and its git folder's `commondir`.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::infrastructure::services::bounded_file::{self, Links};

const GIT_DIR: &str = ".git";
/// A pointer file holds one path; a larger one is skipped.
const MAX_POINTER_BYTES: u64 = 4 * 1024;

/// The `info/exclude` that applies to the working tree at `folder` (it may not exist): in its
/// `.git` folder, or for a linked worktree in its repository's. `None` when `folder` is no
/// working tree, or its pointer files cannot be read.
pub(crate) fn of(folder: &Path) -> Option<PathBuf> {
    let dot_git = folder.join(GIT_DIR);
    let common = if fs::metadata(&dot_git).ok()?.is_dir() {
        dot_git
    } else {
        let pointer = first_line(&dot_git)?;
        let git_dir = folder.join(pointer.strip_prefix("gitdir:")?.trim());
        let common = first_line(&git_dir.join("commondir"))?;
        git_dir.join(common.trim())
    };
    Some(common.join("info/exclude"))
}

/// The first line of the pointer file at `path`; `None` when it is missing, or (logged) when it
/// is not a small regular file or cannot be read.
fn first_line(path: &Path) -> Option<String> {
    let content = bounded_file::read(path, MAX_POINTER_BYTES, Links::Refused)
        .inspect_err(|error| {
            if error.kind() != ErrorKind::NotFound {
                tracing::warn!(file = %path.display(), %error, "git pointer file skipped");
            }
        })
        .ok()?;
    let text = String::from_utf8(content).ok()?;
    text.lines().next().map(str::to_owned)
}
