use std::path::{Path, PathBuf};

use crate::domain::types::files_error::FilesError;

/// The folder a tree is rooted at: an absolute path, already canonicalized by whoever built it
/// (the filesystem is asked behind a port, not here). Nothing outside it may be touched.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileRoot(PathBuf);

impl FileRoot {
    /// Wraps the already canonical `path`.
    ///
    /// # Errors
    ///
    /// `RelativeRoot` when `path` is not absolute.
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, FilesError> {
        let path = path.into();
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(FilesError::RelativeRoot(path.display().to_string()))
        }
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    /// `path` (canonical) is the root or lies under it. Compared component by component, so
    /// `/code/app-old` is not inside `/code/app`.
    pub fn contains(&self, path: &Path) -> bool {
        path.starts_with(&self.0)
    }

    /// `path` (canonical) is the root itself.
    pub fn is_root(&self, path: &Path) -> bool {
        path == self.0
    }

    /// `path` relative to the root (`/code/app/src/a.rs` → `src/a.rs`); `None` outside it.
    pub fn relative<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        path.strip_prefix(&self.0).ok()
    }

    /// `raw` (absolute, or relative to the root; empty is the root) as a path to check. Not
    /// canonical: `..` and symlinks are resolved by the filesystem afterwards.
    pub fn resolve(&self, raw: &str) -> PathBuf {
        if raw.is_empty() {
            self.0.clone()
        } else {
            self.0.join(raw)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> FileRoot {
        FileRoot::new("/code/app").expect("absolute")
    }

    #[test]
    fn must_be_absolute() {
        assert_eq!(
            FileRoot::new("app"),
            Err(FilesError::RelativeRoot("app".to_owned()))
        );
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn contains_itself_and_what_is_under_it() {
        assert!(root().contains(Path::new("/code/app")));
        assert!(root().contains(Path::new("/code/app/src/main.rs")));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn does_not_contain_siblings_with_a_common_prefix_or_parents() {
        assert!(!root().contains(Path::new("/code/app-old/a.rs")));
        assert!(!root().contains(Path::new("/code")));
        assert!(!root().contains(Path::new("/etc/passwd")));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn knows_its_own_path() {
        assert!(root().is_root(Path::new("/code/app")));
        assert!(!root().is_root(Path::new("/code/app/src")));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn resolves_relative_absolute_and_empty_input() {
        assert_eq!(root().resolve(""), PathBuf::from("/code/app"));
        assert_eq!(
            root().resolve("src/a.rs"),
            PathBuf::from("/code/app/src/a.rs")
        );
        assert_eq!(root().resolve("/code/app/b"), PathBuf::from("/code/app/b"));
    }

    #[test]
    #[cfg_attr(
        not(unix),
        ignore = "Windows port T5: Unix paths in the test or in what it checks"
    )]
    fn paths_relative_to_the_root() {
        assert_eq!(
            root().relative(Path::new("/code/app/src/a.rs")),
            Some(Path::new("src/a.rs"))
        );
        assert_eq!(root().relative(Path::new("/etc")), None);
    }
}
