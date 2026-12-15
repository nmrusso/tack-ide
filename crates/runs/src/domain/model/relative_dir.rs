use std::path::{Path, PathBuf};

use shared::{PathError, RelativePath};

use crate::domain::types::run_error::RunError;

/// A folder inside a worktree, relative to its root (`""`: the root). It never leaves it: no
/// absolute path, no `..` (the kernel's `RelativePath` rule, on the trimmed form field).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RelativeDir(RelativePath);

impl RelativeDir {
    pub const MAX_LEN: usize = 500;

    pub fn parse(text: &str) -> Result<Self, RunError> {
        let trimmed = text.trim();
        let invalid = |reason: &str| {
            RunError::InvalidConfiguration(format!("working folder `{trimmed}`: {reason}"))
        };
        if trimmed.chars().count() > Self::MAX_LEN {
            return Err(invalid("too long"));
        }
        RelativePath::parse(trimmed)
            .map(Self)
            .map_err(|error| match error {
                PathError::ControlCharacter => invalid("control characters"),
                PathError::ParentDir => invalid("it must stay inside the worktree"),
                PathError::NotRelative | PathError::NotAbsolute => {
                    invalid("it must be relative to the worktree")
                }
            })
    }

    /// The folder in `worktree`.
    pub fn resolve(&self, worktree: &Path) -> PathBuf {
        self.0.resolve(worktree)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(text: &str) -> String {
        match RelativeDir::parse(text) {
            Err(RunError::InvalidConfiguration(reason)) => reason,
            other => panic!("{text:?} gave {other:?}"),
        }
    }

    #[test]
    fn the_root_and_sub_folders_resolve_in_the_worktree() {
        let root = Path::new("/work/app");
        assert_eq!(RelativeDir::parse("").unwrap().resolve(root), root);
        assert_eq!(RelativeDir::parse(".").unwrap().resolve(root), root);
        assert_eq!(
            RelativeDir::parse("./apps/web/").unwrap().resolve(root),
            Path::new("/work/app/apps/web")
        );
        assert_eq!(
            RelativeDir::parse(" apps/./web ").unwrap().as_str(),
            "apps/web"
        );
    }

    #[test]
    fn it_never_leaves_the_worktree() {
        assert_eq!(
            reason("/etc"),
            "working folder `/etc`: it must be relative to the worktree"
        );
        assert_eq!(
            reason("../other"),
            "working folder `../other`: it must stay inside the worktree"
        );
        assert_eq!(
            reason("apps/../../x"),
            "working folder `apps/../../x`: it must stay inside the worktree"
        );
    }

    #[test]
    fn control_characters_and_long_folders_are_refused() {
        assert_eq!(reason("a\0b"), "working folder `a\0b`: control characters");
        let long = "a".repeat(RelativeDir::MAX_LEN + 1);
        assert_eq!(reason(&long), format!("working folder `{long}`: too long"));
    }
}
