use std::fmt;
use std::path::{Path, PathBuf};

use crate::paths::path_error::PathError;
use crate::paths::refuse_control_characters;

/// A path inside a root, relative to it, normalized and `/`-separated (`apps/web`; `""`: the
/// root itself). It never leaves its root: never absolute, never with `..` (the rule is in
/// `crate::paths`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RelativePath(String);

impl RelativePath {
    /// The root itself (`""`).
    pub fn root() -> Self {
        Self::default()
    }

    /// `text` normalized: `.`, repeated and trailing `/` dropped.
    ///
    /// # Errors
    ///
    /// `ControlCharacter`, `NotRelative` (starts with `/`, `\` or a drive like `C:`; on Windows
    /// also a `:` in any component, a drive or a file's alternate stream there), or `ParentDir`
    /// (a `..` component), checked in that order. On Windows `\` separates as `/` does (a
    /// `..\x` climbs there), and the path is kept `/`-separated.
    pub fn parse(text: &str) -> Result<Self, PathError> {
        refuse_control_characters(text)?;
        if text.starts_with(['/', '\\']) || has_drive_prefix(text) {
            return Err(PathError::NotRelative);
        }
        let separators: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };
        if cfg!(windows) && text.contains(':') {
            return Err(PathError::NotRelative);
        }
        let mut parts = Vec::new();
        for part in text.split(separators) {
            match part {
                "" | "." => {}
                ".." => return Err(PathError::ParentDir),
                part => parts.push(part),
            }
        }
        Ok(Self(parts.join("/")))
    }

    pub fn is_root(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Its components, outermost first (none for the root).
    pub fn components(&self) -> impl Iterator<Item = &str> {
        self.0.split('/').filter(|part| !part.is_empty())
    }

    /// The path in `root`, joined component by component, so it has the system's separators
    /// (`C:\\work\\app\\src\\main.rs` on Windows, never `C:\\work\\app\\src/main.rs`).
    pub fn resolve(&self, root: &Path) -> PathBuf {
        let mut path = root.to_path_buf();
        path.extend(self.components());
        path
    }
}

impl fmt::Display for RelativePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A Windows drive (`C:`): an ASCII letter and a colon at the start.
fn has_drive_prefix(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(
        (chars.next(), chars.next()),
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic()
    )
}
