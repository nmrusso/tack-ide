use providers::HookDecisionError;
use thiserror::Error;

use crate::domain::model::pending_request_id::PendingRequestId;

/// Everything that can go wrong in the Inbox module. A cause is `source()`, not in `Display`
/// (render both with `shared::error_chain`).
#[derive(Debug, Error)]
pub enum InboxError {
    #[error("invalid session id `{0}`")]
    InvalidSessionId(String),
    /// Unknown, or no longer pending (answered, in the app or in the terminal).
    #[error("request {0} is not pending")]
    RequestNotFound(PendingRequestId),
    /// The request's hook stopped waiting before the answer reached it (the user answered in
    /// the terminal meanwhile, or the CLI ended): nothing was sent. The cause is why the
    /// decision did not reach the hook; `None` when the request had no hook waiting at all.
    #[error("request {request} was answered elsewhere or ended before the answer reached it")]
    RequestGone {
        request: PendingRequestId,
        #[source]
        cause: Option<HookDecisionError>,
    },
    /// That kind of request takes no such answer (e.g. approving a plan: only its terminal can).
    #[error("{0}")]
    AnswerNotSupported(String),
    /// The answer does not fit the request (an unknown suggestion or question, no answers).
    #[error("invalid answer: {0}")]
    InvalidAnswer(String),
}
