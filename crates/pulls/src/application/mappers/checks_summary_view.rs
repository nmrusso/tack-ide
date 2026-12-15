use serde::Serialize;

use crate::application::mappers::checks_state_view::ChecksStateView;
use crate::domain::model::checks_summary::ChecksSummary;

/// The CI of a pull request at a glance: the state of the whole and how many checks are in
/// each state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChecksSummaryView {
    pub state: ChecksStateView,
    pub passing: u32,
    pub failing: u32,
    pub pending: u32,
    pub skipped: u32,
    pub total: u32,
}

impl From<ChecksSummary> for ChecksSummaryView {
    fn from(summary: ChecksSummary) -> Self {
        Self {
            state: summary.state().into(),
            passing: summary.passing,
            failing: summary.failing,
            pending: summary.pending,
            skipped: summary.skipped,
            total: summary.total(),
        }
    }
}
