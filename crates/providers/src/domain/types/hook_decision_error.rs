use std::io;

use thiserror::Error;

use crate::domain::types::hook_request_id::HookRequestId;

/// Why a decision did not reach the hook waiting on a request (`HookDecisions::send`). Either
/// way the request no longer waits. `Display` is only this error; the I/O cause is `source()`
/// (render both with `shared::error_chain`).
#[derive(Debug, Error)]
pub enum HookDecisionError {
    /// No hook waits on that request any more: answered, released, or ended (the user answered
    /// in the terminal, the turn was interrupted, the CLI exited).
    #[error("permission request {0} is no longer waiting")]
    Gone(HookRequestId),
    /// The hook was waiting, but the reply could not be written to it (it went away meanwhile).
    #[error("the reply to permission request {request} did not reach its hook")]
    Undelivered {
        request: HookRequestId,
        #[source]
        cause: io::Error,
    },
}
