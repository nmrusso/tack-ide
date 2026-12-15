use std::path::PathBuf;

/// Where a directory sits in git: the root of its worktree and the repository it belongs to
/// (the common git dir every worktree of the repo shares).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GitLocation {
    pub root: PathBuf,
    pub repository: PathBuf,
}
