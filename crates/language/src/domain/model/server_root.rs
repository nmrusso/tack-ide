use std::path::{Path, PathBuf};

use crate::domain::types::language_error::LanguageError;

/// The absolute directory a language server analyses (the session's current directory, so each
/// worktree gets its own server). Whether it exists is checked when the server starts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ServerRoot(PathBuf);

impl ServerRoot {
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, LanguageError> {
        let path = path.into();
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(LanguageError::RelativeRoot(path.display().to_string()))
        }
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn accepts_an_absolute_path() {
        let root = ServerRoot::new("/work/repo").expect("absolute");
        assert_eq!(root.as_path(), Path::new("/work/repo"));
    }

    #[test]
    fn rejects_a_relative_or_empty_path() {
        assert_eq!(
            ServerRoot::new("repo"),
            Err(LanguageError::RelativeRoot("repo".to_owned()))
        );
        assert!(ServerRoot::new("").is_err());
    }
}
