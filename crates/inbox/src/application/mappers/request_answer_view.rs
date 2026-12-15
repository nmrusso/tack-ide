use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::types::request_answer::RequestAnswer;

/// The user's answer, from the UI:
///
/// - `{ kind: "allow" }`: run it, this once (permission requests).
/// - `{ kind: "allowAlways", suggestion }`: run it and keep `suggestions[suggestion]`.
/// - `{ kind: "deny", message }`: do not run it; `message` (may be empty) tells the agent why.
///   For a plan: send it back to keep planning, `message` being the feedback.
/// - `{ kind: "answers", answers }`: a question request's answers by question text (several
///   options of a multi-select question joined by `", "`; free text as typed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RequestAnswerView {
    Allow,
    AllowAlways { suggestion: u32 },
    Deny { message: String },
    Answers { answers: BTreeMap<String, String> },
}

impl From<RequestAnswerView> for RequestAnswer {
    fn from(view: RequestAnswerView) -> Self {
        match view {
            RequestAnswerView::Allow => Self::Allow,
            RequestAnswerView::AllowAlways { suggestion } => Self::AllowAlways {
                suggestion: usize::try_from(suggestion).unwrap_or(usize::MAX),
            },
            RequestAnswerView::Deny { message } => Self::Deny { message },
            RequestAnswerView::Answers { answers } => Self::Answers(answers),
        }
    }
}
