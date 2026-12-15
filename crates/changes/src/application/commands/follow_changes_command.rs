use std::path::PathBuf;

/// Keep the changes of the worktree at `root` fresh from now on (it is shown): watch its git
/// state, and announce `ChangesUpdated` when it or its working tree changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowChangesCommand {
    /// The root of the worktree (as `ListChanges` returned it).
    pub root: PathBuf,
}
