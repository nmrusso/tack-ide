use std::path::Path;

/// Port: the git branch checked out in a folder. Blocking (asks git), bounded by a timeout.
pub trait BranchLookup: Send + Sync {
    /// The branch checked out where `folder` is; `None` when it is not in a git worktree, its
    /// `HEAD` is detached, or git does not answer in time.
    fn current_branch(&self, folder: &Path) -> Option<String>;
}
