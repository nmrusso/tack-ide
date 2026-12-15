use std::path::PathBuf;

/// Files of the worktree at `worktree` may have changed: its unsent comments follow their
/// lines, or become outdated. Not exposed to the UI (`ChangesUpdated` dispatches it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReanchorReviewCommentsCommand {
    pub worktree: PathBuf,
}
