use std::borrow::Cow;
use std::path::{Path, PathBuf};

use crate::paths::path_comparison::is_within;

/// A folder as the app names it (`given`) and as the system resolves it (`real`, every link
/// followed): they differ when the path goes through a link, as `/var` and `/tmp` do on macOS
/// (`/private/var`, `/private/tmp`). A file watcher reports the real one on macOS (FSEvents) and
/// the given one on Linux (inotify); comparing what it reports with what the app holds needs
/// one spelling. Nothing is read from the filesystem: the caller resolves `real`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathAlias {
    given: PathBuf,
    real: PathBuf,
}

impl PathAlias {
    pub fn new(given: impl Into<PathBuf>, real: impl Into<PathBuf>) -> Self {
        Self {
            given: given.into(),
            real: real.into(),
        }
    }

    pub fn given(&self) -> &Path {
        &self.given
    }

    pub fn real(&self) -> &Path {
        &self.real
    }

    /// `path` spelled from the given folder: one under the real folder is moved under the given
    /// one; any other is returned as it is.
    pub fn to_given<'a>(&self, path: &'a Path) -> Cow<'a, Path> {
        if self.real == self.given || is_within(path, &self.given) {
            return Cow::Borrowed(path);
        }
        match path.strip_prefix(&self.real) {
            Ok(rest) if rest.as_os_str().is_empty() => Cow::Owned(self.given.clone()),
            Ok(rest) => Cow::Owned(self.given.join(rest)),
            Err(_) => Cow::Borrowed(path),
        }
    }

    /// Whether `path` is the folder or under it, in either spelling.
    pub fn contains(&self, path: &Path) -> bool {
        is_within(path, &self.given) || is_within(path, &self.real)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn macos_tmp() -> PathAlias {
        PathAlias::new("/tmp/project", "/private/tmp/project")
    }

    #[test]
    fn a_path_under_the_real_folder_is_spelled_from_the_given_one() {
        let alias = macos_tmp();

        assert_eq!(
            alias.to_given(Path::new("/private/tmp/project/src/main.rs")),
            Path::new("/tmp/project/src/main.rs")
        );
        assert_eq!(
            alias.to_given(Path::new("/private/tmp/project")),
            Path::new("/tmp/project")
        );
    }

    #[test]
    fn a_path_already_given_or_elsewhere_is_left_as_it_is() {
        let alias = macos_tmp();

        assert_eq!(
            alias.to_given(Path::new("/tmp/project/a")),
            Path::new("/tmp/project/a")
        );
        assert_eq!(
            alias.to_given(Path::new("/private/tmp/projects/a")),
            Path::new("/private/tmp/projects/a")
        );
        assert!(alias.contains(Path::new("/private/tmp/project/a")));
        assert!(alias.contains(Path::new("/tmp/project")));
        assert!(!alias.contains(Path::new("/private/tmp/projects")));
    }

    #[test]
    fn without_a_link_nothing_changes() {
        let alias = PathAlias::new("/work/app", "/work/app");

        assert_eq!(
            alias.to_given(Path::new("/work/app/a")),
            Path::new("/work/app/a")
        );
    }
}
