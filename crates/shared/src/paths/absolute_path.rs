use std::path::{Component, Path, PathBuf};

use crate::paths::path_error::PathError;
use crate::paths::refuse_control_characters;

/// An absolute path, normalized (the rule is in `crate::paths`): the one key of a worktree, so
/// `/work/app/`, `/work/./app` and `/work/app` are the same worktree in every module. Nothing is
/// read from the filesystem.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AbsolutePath(PathBuf);

impl AbsolutePath {
    /// `text` normalized: `.`, repeated and trailing `/` dropped.
    ///
    /// # Errors
    ///
    /// `ControlCharacter`, `NotAbsolute`, or `ParentDir` (a `..` component), checked in that
    /// order.
    pub fn parse(text: &str) -> Result<Self, PathError> {
        refuse_control_characters(text)?;
        let path = Path::new(text);
        if !path.is_absolute() {
            return Err(PathError::NotAbsolute);
        }
        if path
            .components()
            .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(PathError::ParentDir);
        }
        Ok(Self(path.components().collect()))
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    pub fn into_path_buf(self) -> PathBuf {
        self.0
    }
}

impl AsRef<Path> for AbsolutePath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl From<AbsolutePath> for PathBuf {
    fn from(path: AbsolutePath) -> Self {
        path.0
    }
}
