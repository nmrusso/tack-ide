/// Where one CI check stands, grouped the way the user reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CheckState {
    /// It failed (also timed out, was cancelled, needs an action or could not start).
    Failing,
    /// Queued, waiting or running.
    Pending,
    /// It succeeded.
    Passing,
    /// It did not count (skipped, neutral, stale).
    Skipped,
}
