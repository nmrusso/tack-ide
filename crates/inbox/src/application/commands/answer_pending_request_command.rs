use serde::Deserialize;

use crate::application::mappers::request_answer_view::RequestAnswerView;

/// Answer a pending request from the app (`requestId` as listed, of session `sessionId`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AnswerPendingRequestCommand {
    pub session_id: String,
    pub request_id: String,
    pub answer: RequestAnswerView,
}
