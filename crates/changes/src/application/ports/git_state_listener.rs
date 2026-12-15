use crate::domain::types::git_location::GitLocation;
use crate::domain::types::refresh_reason::RefreshReason;

/// Port: told when the changes of a watched worktree may be different (a `GitStateWatcher`
/// calls it once per burst, from its own thread).
pub trait GitStateListener: Send + Sync {
    /// The worktree at `location` changed for `reasons` (sorted, no repeats).
    fn git_state_changed(&self, location: &GitLocation, reasons: &[RefreshReason]);
}
