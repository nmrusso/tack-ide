use serde::Serialize;

use crate::domain::types::review_error::ReviewError;

shared::command_error!(
    /// What a review command rejects with, for the UI: `{ kind, message }`.
    ReviewCommandError,
    ReviewErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ReviewErrorKind {
    /// The request itself is wrong (an id, a path, a line range or a snippet that does not match
    /// it).
    InvalidInput,
    /// The comment is empty or blank.
    EmptyBody,
    /// The comment is longer than 10000 characters.
    BodyTooLong,
    /// No such comment.
    NotFound,
    /// The comment was sent: it is not edited any more.
    AlreadySent,
    /// The context has no unsent comment.
    NothingToSend,
    /// The review is no longer the previewed one (a comment, its lines or the subagent's details
    /// changed): nothing was sent. Preview it again.
    PreviewOutdated,
    /// The session is not known.
    SessionNotFound,
    /// The session cannot take the review now (the message says why: its CLI exited, is not
    /// running, waits for an answer to its own prompt).
    SessionUnavailable,
    /// Writing the review to the session's terminal failed.
    SendFailed,
    /// The database only accepts reads: nothing can be saved on this run.
    StorageReadOnly,
    /// The change could not be saved.
    Storage,
    /// The command's background task broke.
    Internal,
}

/// Expected answers, not failures: what the user typed broke a rule, nothing to send, a
/// review that changed since its preview, a session that cannot take it now.
impl shared::CommandFailureKind for ReviewErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::EmptyBody
                | Self::BodyTooLong
                | Self::AlreadySent
                | Self::NothingToSend
                | Self::PreviewOutdated
                | Self::SessionUnavailable
        )
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<ReviewError> for ReviewCommandError {
    fn from(error: ReviewError) -> Self {
        let kind = match &error {
            ReviewError::InvalidId(_)
            | ReviewError::InvalidPath { .. }
            | ReviewError::InvalidLines { .. }
            | ReviewError::SnippetMismatch { .. } => ReviewErrorKind::InvalidInput,
            ReviewError::EmptyBody => ReviewErrorKind::EmptyBody,
            ReviewError::BodyTooLong { .. } => ReviewErrorKind::BodyTooLong,
            ReviewError::CommentNotFound(_) => ReviewErrorKind::NotFound,
            ReviewError::AlreadySent(_) => ReviewErrorKind::AlreadySent,
            ReviewError::NothingToSend => ReviewErrorKind::NothingToSend,
            ReviewError::PreviewOutdated => ReviewErrorKind::PreviewOutdated,
            ReviewError::SessionNotFound(_) => ReviewErrorKind::SessionNotFound,
            ReviewError::SessionUnavailable(_) => ReviewErrorKind::SessionUnavailable,
            ReviewError::SendFailed(_) | ReviewError::FileUnreadable(_) => {
                ReviewErrorKind::SendFailed
            }
            ReviewError::StorageReadOnly => ReviewErrorKind::StorageReadOnly,
            ReviewError::Storage(_) => ReviewErrorKind::Storage,
        };
        Self::new(kind, error.to_string())
    }
}
