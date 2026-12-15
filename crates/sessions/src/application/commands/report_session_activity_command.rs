use crate::domain::types::reported_activity::ReportedActivity;

/// A session's CLI reported its activity (a Claude hook, a Codex `notify`). Not exposed to the
/// UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportSessionActivityCommand {
    pub report: ReportedActivity,
}
