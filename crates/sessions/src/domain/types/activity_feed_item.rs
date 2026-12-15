use crate::domain::types::reported_activity::ReportedActivity;

/// What the activity feed delivers: a report, or word that `skipped` reports were lost on the
/// way (the feed fell behind), after which what the sessions know of their CLIs is unsure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityFeedItem {
    Reported(ReportedActivity),
    Lost { skipped: u64 },
}
