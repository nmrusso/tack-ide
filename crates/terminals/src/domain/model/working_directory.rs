use std::path::{Path, PathBuf};

use crate::domain::types::terminal_error::TerminalError;

/// The absolute directory a terminal starts in. Whether it exists is checked when spawning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkingDirectory(PathBuf);

impl WorkingDirectory {
    /// Wraps the absolute `path`.
    ///
    /// # Errors
    ///
    /// `RelativeWorkingDirectory` when `path` is not absolute.
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, TerminalError> {
        let path = path.into();
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(TerminalError::RelativeWorkingDirectory(
                path.display().to_string(),
            ))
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
        let cwd = WorkingDirectory::new("/home/someone/project").expect("absolute");
        assert_eq!(cwd.as_path(), Path::new("/home/someone/project"));
    }

    #[test]
    fn rejects_a_relative_or_empty_path() {
        assert_eq!(
            WorkingDirectory::new("project"),
            Err(TerminalError::RelativeWorkingDirectory(
                "project".to_owned()
            ))
        );
        assert!(WorkingDirectory::new("").is_err());
    }
}
