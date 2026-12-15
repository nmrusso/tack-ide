use serde::Serialize;

use crate::domain::types::inbox_error::InboxError;

shared::command_error!(
    /// What an inbox command rejects with, for the UI: `{ kind, message }`.
    InboxCommandError,
    InboxErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum InboxErrorKind {
    /// The request itself is wrong (id format).
    InvalidInput,
    /// The request is no longer pending (answered, in the app or in the terminal): drop it.
    NotFound,
    /// It was answered in the terminal (or its CLI ended) before the answer reached it: nothing
    /// was sent, and it left the inbox.
    Gone,
    /// That request takes no such answer (approving a plan: only in its terminal).
    NotSupported,
    /// The answer does not fit the request (unknown suggestion or question, no answers).
    InvalidAnswer,
    /// The command's background task broke.
    Internal,
}

/// Expected answers, not failures: the user answered in the terminal first, or another window
/// already answered.
impl shared::CommandFailureKind for InboxErrorKind {
    fn is_expected(&self) -> bool {
        matches!(self, Self::NotFound | Self::Gone)
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<InboxError> for InboxCommandError {
    fn from(error: InboxError) -> Self {
        let kind = match &error {
            InboxError::InvalidSessionId(_) => InboxErrorKind::InvalidInput,
            InboxError::RequestNotFound(_) => InboxErrorKind::NotFound,
            InboxError::RequestGone { .. } => InboxErrorKind::Gone,
            InboxError::AnswerNotSupported(_) => InboxErrorKind::NotSupported,
            InboxError::InvalidAnswer(_) => InboxErrorKind::InvalidAnswer,
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
