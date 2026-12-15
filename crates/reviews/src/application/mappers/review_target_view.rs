use serde::Serialize;

use crate::domain::types::review_target::ReviewTarget;

/// Who a review is about, for the UI (the message always goes to the session).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ReviewTargetView {
    /// The session's own work.
    Session,
    /// A subagent's work, passed on by its session; type and description `null` when the app no
    /// longer knows it.
    Subagent {
        agent_id: String,
        agent_type: Option<String>,
        description: Option<String>,
    },
}

impl From<&ReviewTarget> for ReviewTargetView {
    fn from(target: &ReviewTarget) -> Self {
        match target {
            ReviewTarget::Session => Self::Session,
            ReviewTarget::Subagent {
                agent_id,
                agent_type,
                description,
            } => Self::Subagent {
                agent_id: agent_id.to_string(),
                agent_type: agent_type.clone(),
                description: description.clone(),
            },
        }
    }
}
