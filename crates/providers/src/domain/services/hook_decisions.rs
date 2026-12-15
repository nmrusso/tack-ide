use crate::domain::types::hook_decision_error::HookDecisionError;
use crate::domain::types::hook_request_id::HookRequestId;
use crate::domain::types::permission_decision::PermissionDecision;

/// Port: answers a hook that waits for the app's decision (`ClaudePermissionRequest::awaiting`).
///
/// `None` releases the hook without a decision: the CLI's own prompt stays the way to answer.
/// Each request is answered at most once; answering one that is gone (answered, released, or
/// whose hook ended) is `HookDecisionError::Gone`; a reply the hook could not be given is
/// `HookDecisionError::Undelivered`, with the I/O error as its cause.
pub trait HookDecisions: Send + Sync {
    /// Answers the hook waiting on `request` with `decision` (`None`: no decision).
    ///
    /// # Errors
    ///
    /// `Gone` when no hook waits on `request` any more; `Undelivered` when the reply could not be
    /// written to it.
    fn send(
        &self,
        request: &HookRequestId,
        decision: Option<&PermissionDecision>,
    ) -> Result<(), HookDecisionError>;
}
