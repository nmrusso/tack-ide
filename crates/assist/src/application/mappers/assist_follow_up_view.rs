use serde::{Deserialize, Serialize};

use crate::domain::model::follow_up::FollowUp;

/// The attempt a follow-up refines: what was asked and what the agent answered (the code of an
/// edit, the Markdown of a question).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistFollowUpView {
    pub previous_instruction: String,
    pub previous_answer: String,
}

impl From<AssistFollowUpView> for FollowUp {
    fn from(view: AssistFollowUpView) -> Self {
        Self {
            previous_instruction: view.previous_instruction,
            previous_answer: view.previous_answer,
        }
    }
}
