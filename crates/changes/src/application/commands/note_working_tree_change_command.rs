use std::path::PathBuf;

/// Files changed on disk under `root` (the Files module's watched folder): the followed
/// worktrees they are in may have other changes now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteWorkingTreeChangeCommand {
    pub root: PathBuf,
    /// The entries that changed; empty (or just `root`) means anything under `root`.
    pub paths: Vec<PathBuf>,
}
