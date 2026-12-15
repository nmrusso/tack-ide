use serde::Serialize;

use crate::domain::types::review_decision::ReviewDecision;

/// `ReviewDecision` for the UI (the review mark).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ReviewDecisionView {
    Approved,
    ChangesRequested,
    ReviewRequired,
}

impl From<ReviewDecision> for ReviewDecisionView {
    fn from(decision: ReviewDecision) -> Self {
        match decision {
            ReviewDecision::Approved => Self::Approved,
            ReviewDecision::ChangesRequested => Self::ChangesRequested,
            ReviewDecision::ReviewRequired => Self::ReviewRequired,
        }
    }
}
