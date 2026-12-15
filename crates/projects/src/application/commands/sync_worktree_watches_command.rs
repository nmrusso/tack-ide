/// Watch the worktrees of every open project (and stop watching closed ones). Dispatched when
/// the module starts and whenever a project opens or closes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SyncWorktreeWatchesCommand {}
