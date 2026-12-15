use std::fmt;

use crate::domain::types::changes_error::ChangesError;

/// A file's path relative to the root of its worktree, as git writes it (`src/main.rs`).
///
/// Never absolute and never climbing out with `..`, so joining it to a worktree root stays
/// inside (symlinks are checked where the file is read).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RepoPath(String);

impl RepoPath {
    /// Checks `path` against the rules above.
    ///
    /// # Errors
    ///
    /// `InvalidPath` (with the reason) when `path` is empty, absolute, holds a NUL byte or climbs
    /// out with `..`.
    pub fn new(path: impl Into<String>) -> Result<Self, ChangesError> {
        let path = path.into();
        let invalid = |reason: &str| ChangesError::InvalidPath {
            path: path.clone(),
            reason: reason.to_owned(),
        };
        if path.is_empty() {
            return Err(invalid("empty"));
        }
        if path.starts_with('/') || path.starts_with('\\') {
            return Err(invalid("must be relative to the worktree root"));
        }
        if path.contains('\0') {
            return Err(invalid("contains a NUL byte"));
        }
        if path
            .split(['/', '\\'])
            .any(|component| component == ".." || component == "." || component.is_empty())
        {
            return Err(invalid("must not contain `.`, `..` or empty components"));
        }
        Ok(Self(path))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RepoPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_relative_paths() {
        assert_eq!(
            RepoPath::new("src/main.rs").expect("valid").as_str(),
            "src/main.rs"
        );
        assert!(RepoPath::new("a file with spaces.txt").is_ok());
        assert!(RepoPath::new(".github/workflows/ci.yml").is_ok());
    }

    #[test]
    fn rejects_paths_that_leave_the_worktree() {
        for path in [
            "",
            "/etc/passwd",
            "../x",
            "a/../../x",
            "a/./b",
            "a//b",
            "a\0b",
            "a/",
        ] {
            assert!(
                matches!(RepoPath::new(path), Err(ChangesError::InvalidPath { .. })),
                "{path:?}"
            );
        }
    }
}
