use std::path::PathBuf;

/// A working tree of a project's repository, as git lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectWorktree {
    /// Its folder (canonical).
    pub path: PathBuf,
    /// The branch checked out; `None` when `HEAD` is detached.
    pub branch: Option<String>,
    /// The commit checked out; `None` before the first commit.
    pub head: Option<String>,
    /// The repository's own folder (listed first), as opposed to a linked worktree.
    pub is_main: bool,
    /// Locked: git will not prune, move or remove it.
    pub locked: bool,
    /// Its folder is gone: git can prune it.
    pub prunable: bool,
}
