use providers::ActivityReported;

/// Apply what a session's CLI reported (a Claude hook, a waiting hook that ended) to its pending
/// requests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordRequestActivityCommand {
    pub activity: ActivityReported,
}
