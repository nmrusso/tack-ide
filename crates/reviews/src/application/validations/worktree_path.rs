use std::path::PathBuf;

use shared::{AbsolutePath, PathError};

use crate::domain::types::review_error::ReviewError;

/// The root of the worktree a diff is of, as the UI sends it: an absolute path without `..` or
/// control characters, normalized by the kernel's `AbsolutePath` (it is the key comments are
/// stored under; nothing is read from it here).
pub(crate) fn worktree_path(raw: &str) -> Result<PathBuf, ReviewError> {
    AbsolutePath::parse(raw)
        .map(AbsolutePath::into_path_buf)
        .map_err(|error| ReviewError::InvalidPath {
            path: raw.to_owned(),
            reason: match error {
                PathError::ControlCharacter => "must not contain control characters",
                PathError::ParentDir => "must not contain `.` or `..`",
                PathError::NotAbsolute | PathError::NotRelative => "must be absolute",
            }
            .to_owned(),
        })
}
