use std::path::PathBuf;

use projects::ProjectId;

/// What the module needs to know of an open session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSession {
    pub project_id: ProjectId,
    /// Where its main agent works, the most specific first (its active worktree, then the folder
    /// its CLI started in): what a relative path is relative to.
    pub folders: Vec<PathBuf>,
    /// The folder whose changes tell what its CLI writes, while that CLI runs; `None` for a
    /// session whose CLI says what it writes (Claude), or that runs none.
    pub followed_folder: Option<PathBuf>,
    /// Its agent is in a turn.
    pub working: bool,
}
