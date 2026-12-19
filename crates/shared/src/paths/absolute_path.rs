use std::ffi::OsString;
use std::path::{Component, Path, PathBuf, Prefix};

use crate::paths::path_error::PathError;
use crate::paths::refuse_control_characters;

/// An absolute path, normalized (the rule is in `crate::paths`): the one key of a worktree, so
/// `/work/app/`, `/work/./app` and `/work/app` are the same worktree in every module (on Windows
/// also `c:/work/app`, `\\?\C:\work\app` and `C:\work\app`). Nothing is read from the
/// filesystem.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AbsolutePath(PathBuf);

impl AbsolutePath {
    /// `text` normalized: `.`, repeated and trailing `/` dropped; on Windows also the separators
    /// made `\\`, a drive letter upper case and the verbatim prefix (`\\?\`) taken off when a plain
    /// path names the same file (what `dunce::simplified` decides).
    ///
    /// # Errors
    ///
    /// `ControlCharacter`, `NotAbsolute`, or `ParentDir` (a `..` component), checked in that
    /// order.
    pub fn parse(text: &str) -> Result<Self, PathError> {
        refuse_control_characters(text)?;
        let path = dunce::simplified(Path::new(text));
        if !path.is_absolute() {
            return Err(PathError::NotAbsolute);
        }
        if path
            .components()
            .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(PathError::ParentDir);
        }
        Ok(Self(path.components().map(normalized).collect()))
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    pub fn into_path_buf(self) -> PathBuf {
        self.0
    }
}

/// A component as the key spells it: a drive letter upper case (`c:` is `C:`), any other as it is.
fn normalized(component: Component<'_>) -> OsString {
    match component {
        Component::Prefix(prefix) => match prefix.kind() {
            Prefix::Disk(letter) => format!("{}:", char::from(letter.to_ascii_uppercase())).into(),
            _ => prefix.as_os_str().to_owned(),
        },
        other => other.as_os_str().to_owned(),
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
