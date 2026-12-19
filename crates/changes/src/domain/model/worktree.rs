use std::path::{Path, PathBuf};

/// A worktree of a repository, as `git worktree list` reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub root: PathBuf,
    /// The commit checked out; `None` for a bare repository or before the first commit.
    pub head: Option<String>,
    /// The branch checked out; `None` when detached or bare.
    pub branch: Option<String>,
    /// The repository's own folder (listed first), as opposed to a linked worktree.
    pub main: bool,
    pub bare: bool,
    /// Locked (`git worktree lock`): git will not prune, move or remove it.
    pub locked: bool,
    /// Git can prune it: its folder is gone.
    pub prunable: bool,
}

impl Worktree {
    /// Whether there is a checkout on disk to read changes from.
    pub fn has_checkout(&self) -> bool {
        !self.bare && !self.prunable
    }

    pub fn is_rooted_at(&self, root: &Path) -> bool {
        shared::is_same_path(&self.root, root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worktree() -> Worktree {
        Worktree {
            root: PathBuf::from("/repo"),
            head: Some("abc".to_owned()),
            branch: Some("main".to_owned()),
            main: true,
            bare: false,
            locked: false,
            prunable: false,
        }
    }

    #[test]
    fn bare_or_prunable_worktrees_have_no_checkout() {
        assert!(worktree().has_checkout());
        assert!(
            !Worktree {
                bare: true,
                ..worktree()
            }
            .has_checkout()
        );
        assert!(
            !Worktree {
                prunable: true,
                ..worktree()
            }
            .has_checkout()
        );
        assert!(worktree().is_rooted_at(Path::new("/repo")));
    }
}
