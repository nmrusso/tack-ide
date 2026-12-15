use std::fmt;
use std::path::{Path, PathBuf};

/// A branch of a repository: what a pull request is looked up by. Every worktree on the same
/// branch of the same repository shares it, so the host is asked once for all of them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BranchKey {
    repository: PathBuf,
    branch: String,
}

impl BranchKey {
    /// `repository`: the common git dir every worktree of the repository shares.
    pub fn new(repository: impl Into<PathBuf>, branch: impl Into<String>) -> Self {
        Self {
            repository: repository.into(),
            branch: branch.into(),
        }
    }

    pub fn repository(&self) -> &Path {
        &self.repository
    }

    pub fn branch(&self) -> &str {
        &self.branch
    }

    pub fn is_in(&self, repository: &Path) -> bool {
        self.repository == repository
    }
}

impl fmt::Display for BranchKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.branch, self.repository.display())
    }
}
