use std::path::{Path, PathBuf};

use crate::domain::types::project_error::ProjectError;

/// The folder a project is: an absolute path, already canonicalized by whoever built it (the
/// filesystem is checked behind `DirectoryInspector`, not here). Two projects with the same root
/// are the same project.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectRoot(PathBuf);

impl ProjectRoot {
    /// Wraps the already canonical `path`.
    ///
    /// # Errors
    ///
    /// `RelativePath` when `path` is not absolute.
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, ProjectError> {
        let path = path.into();
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(ProjectError::RelativePath(path.display().to_string()))
        }
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    /// The folder's own name (`/home/me/app` → `app`); the whole path when it has none (`/`).
    pub fn folder_name(&self) -> String {
        self.0.file_name().map_or_else(
            || self.0.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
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
        let root = ProjectRoot::new("/home/someone/app").expect("absolute");
        assert_eq!(root.as_path(), Path::new("/home/someone/app"));
    }

    #[test]
    fn rejects_a_relative_or_empty_path() {
        assert_eq!(
            ProjectRoot::new("app"),
            Err(ProjectError::RelativePath("app".to_owned()))
        );
        assert!(ProjectRoot::new("").is_err());
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn its_folder_name_is_the_last_component() {
        let root = ProjectRoot::new("/home/someone/my-app").expect("absolute");
        assert_eq!(root.folder_name(), "my-app");
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn the_filesystem_root_is_named_after_its_path() {
        let root = ProjectRoot::new("/").expect("absolute");
        assert_eq!(root.folder_name(), "/");
    }
}
