use std::path::{Path, PathBuf};

use thiserror::Error;

/// A path that is not valid UTF-8, where only text can go (a row, another module's command).
/// Refused instead of converted lossily, which would name another folder.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("the path {} is not valid UTF-8", path.display())]
pub(crate) struct NonUtf8Path {
    path: PathBuf,
}

impl NonUtf8Path {
    /// `path` as text; refused when it is not UTF-8.
    pub(crate) fn text_of(path: &Path) -> Result<&str, Self> {
        path.to_str().ok_or_else(|| Self {
            path: path.to_path_buf(),
        })
    }
}
