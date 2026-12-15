use std::path::PathBuf;

/// A working tree of a git repository: the main checkout or a linked worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    /// Absolute path of the working tree.
    pub path: PathBuf,
    /// The branch checked out there; `None` when detached (or bare).
    pub branch: Option<String>,
    /// Whether it is the repository's main working tree (the first `git worktree list` entry).
    pub is_main: bool,
}

impl Worktree {
    /// The feature folder this working tree owns: the one named like its branch, or like the
    /// branch's last `/` segment (`feat/login` → `login`). `None` on no branch.
    pub fn feature_name(&self) -> Option<&str> {
        let branch = self.branch.as_deref()?;
        Some(branch.rsplit('/').next().unwrap_or(branch))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(branch: Option<&str>) -> Worktree {
        Worktree {
            path: PathBuf::from("/repo"),
            branch: branch.map(str::to_owned),
            is_main: false,
        }
    }

    #[test]
    fn owns_the_feature_named_like_its_branch() {
        assert_eq!(on(Some("login")).feature_name(), Some("login"));
    }

    #[test]
    fn owns_the_feature_named_like_the_branchs_last_segment() {
        assert_eq!(on(Some("feat/login")).feature_name(), Some("login"));
        assert_eq!(on(Some("user/feat/login")).feature_name(), Some("login"));
    }

    #[test]
    fn owns_no_feature_without_a_branch() {
        assert_eq!(on(None).feature_name(), None);
    }
}
