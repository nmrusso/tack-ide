use providers::ActivityReported;

/// Apply what a session's CLI reported (a Claude hook) to its subagents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordAgentActivityCommand {
    pub activity: ActivityReported,
}
