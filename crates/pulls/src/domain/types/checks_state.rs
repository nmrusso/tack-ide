/// Where the CI of a pull request stands as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChecksState {
    /// Some check failed.
    Failing,
    /// None failed and some are still pending.
    Pending,
    /// Every check that counts passed.
    Passing,
    /// No check that counts (none at all, or all skipped).
    None,
}
