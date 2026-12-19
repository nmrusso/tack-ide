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
        shared::is_within(path, &self.0)
    }

    /// `path` (canonical) is the root itself (in any case on Windows).
    pub fn is_root(&self, path: &Path) -> bool {
        shared::is_same_path(path, &self.0)
    }

    /// `path` relative to the root (`/code/app/src/a.rs` → `src/a.rs`); `None` outside it. Matched
    /// as `contains` matches (no case on Windows).
    pub fn relative<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        if !self.contains(path) {
            return None;
        }
        let mut rest = path.components();
        rest.by_ref()
            .take(self.0.components().count())
            .for_each(drop);
        Some(rest.as_path())
    }

    /// `path` relative to the root as the UI shows it: `/`-separated on every system
    /// (`src/a.rs`, never `src\a.rs`); `None` outside it.
    pub fn relative_text(&self, path: &Path) -> Option<String> {
        let parts: Vec<_> = self
            .relative(path)?
            .components()
            .map(|component| component.as_os_str().to_string_lossy())
            .collect();
        Some(parts.join("/"))
    }

    /// `raw` (absolute, or relative to the root; empty is the root) as a path to check, a relative
    /// one joined component by component (the system's separators). Not canonical: `..` and
    /// symlinks are resolved by the filesystem afterwards.
    pub fn resolve(&self, raw: &str) -> PathBuf {
        let raw = Path::new(raw);
        if raw.is_absolute() {
            return raw.to_path_buf();
        }
        let mut path = self.0.clone();
        path.extend(raw.components());
        path
    }
}

#[cfg(test)]
mod tests {
    use test_support::{abs, abs_path};

    use super::*;

    fn root() -> FileRoot {
        FileRoot::new(abs("/code/app")).expect("absolute")
    }

    #[test]
    fn must_be_absolute() {
        assert_eq!(
            FileRoot::new("app"),
            Err(FilesError::RelativeRoot("app".to_owned()))
        );
    }

    #[test]
    fn contains_itself_and_what_is_under_it() {
        assert!(root().contains(&abs_path("/code/app")));
        assert!(root().contains(&abs_path("/code/app/src/main.rs")));
    }

    #[test]
    fn does_not_contain_siblings_with_a_common_prefix_or_parents() {
        assert!(!root().contains(&abs_path("/code/app-old/a.rs")));
        assert!(!root().contains(&abs_path("/code")));
        assert!(!root().contains(&abs_path("/etc/passwd")));
    }

    #[test]
    fn knows_its_own_path() {
        assert!(root().is_root(&abs_path("/code/app")));
        assert!(!root().is_root(&abs_path("/code/app/src")));
    }

    #[test]
    fn resolves_relative_absolute_and_empty_input() {
        assert_eq!(root().resolve(""), abs_path("/code/app"));
        assert_eq!(root().resolve("src/a.rs"), abs_path("/code/app/src/a.rs"));
        assert_eq!(root().resolve("/code/app/b"), abs_path("/code/app/b"));
    }

    #[test]
    fn paths_relative_to_the_root() {
        assert_eq!(
            root().relative(&abs_path("/code/app/src/a.rs")),
            Some(Path::new("src/a.rs"))
        );
        assert_eq!(root().relative(&abs_path("/etc")), None);
    }

    #[test]
    fn paths_relative_to_the_root_are_shown_with_slashes() {
        assert_eq!(
            root()
                .relative_text(&abs_path("/code/app/src/ui/a.rs"))
                .as_deref(),
            Some("src/ui/a.rs")
        );
        assert_eq!(
            root().relative_text(&abs_path("/code/app")).as_deref(),
            Some("")
        );
        assert_eq!(root().relative_text(&abs_path("/etc")), None);
    }
}
