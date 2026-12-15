use crate::domain::model::assist_request::AssistRequestId;
use crate::domain::types::assist_progress::AssistProgress;

/// A running request moved: more text, a tool use, its result or its failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistProgressed {
    pub request_id: AssistRequestId,
    pub progress: AssistProgress,
}
