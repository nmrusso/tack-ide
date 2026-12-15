use crate::domain::types::assist_failure_kind::AssistFailureKind;

/// A request that ended without a result: its kind and a message for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistFailure {
    pub kind: AssistFailureKind,
    pub message: String,
}

impl AssistFailure {
    pub fn new(kind: AssistFailureKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// The user stopped it.
    pub fn is_cancellation(&self) -> bool {
        self.kind == AssistFailureKind::Cancelled
    }
}
