use thiserror::Error;

/// Everything that can go wrong in the Reviews module (inputs, rules and its ports).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReviewError {
    #[error("invalid id `{0}`")]
    InvalidId(String),
    /// A worktree that is not an absolute folder path, or a file path that leaves it.
    #[error("invalid path `{path}`: {reason}")]
    InvalidPath { path: String, reason: String },
    /// Lines are 1-based and the range runs forward.
    #[error("invalid line range {start}–{end}")]
    InvalidLines { start: u32, end: u32 },
    /// The snippet must be the commented lines, one per line of the range.
    #[error("the snippet has {got} line(s), the range {expected}")]
    SnippetMismatch { expected: u32, got: u32 },
    #[error("a review comment cannot be empty")]
    EmptyBody,
    #[error("a review comment has at most {max} characters")]
    BodyTooLong { max: usize },
    #[error("review comment {0} not found")]
    CommentNotFound(String),
    /// A sent comment is what the agent got: it is not edited any more.
    #[error("review comment {0} was already sent")]
    AlreadySent(String),
    #[error("there is no comment to send")]
    NothingToSend,
    /// Something in the review changed since its preview: the user has not seen what would go.
    #[error("the review changed since it was previewed")]
    PreviewOutdated,
    #[error("session {0} not found")]
    SessionNotFound(String),
    /// The session cannot take the review now (the reason says why: its CLI exited, it waits
    /// for an answer…).
    #[error("the session cannot take the review: {0}")]
    SessionUnavailable(String),
    #[error("the review could not be sent: {0}")]
    SendFailed(String),
    #[error("the file could not be read: {0}")]
    FileUnreadable(String),
    /// The database only accepts reads: nothing can be saved on this run.
    #[error("the change cannot be saved: the database is read-only")]
    StorageReadOnly,
    #[error("the change cannot be saved: {0}")]
    Storage(String),
}
