use shared::SharedError;
use thiserror::Error;

/// Why a hook frame's body was dropped (`hook_envelope_mapper`, `claude_hook_mapper`,
/// `codex_notify_mapper`): logged by the listener (with its cause, `shared::error_chain`), never
/// sent anywhere.
#[derive(Debug, Error)]
pub(crate) enum HookFrameError {
    #[error("not an envelope")]
    NotAnEnvelope(#[source] serde_json::Error),
    #[error("protocol version {0} not supported")]
    UnsupportedVersion(u64),
    #[error("no session id")]
    NoSessionId,
    #[error("invalid session id")]
    InvalidSessionId(#[source] SharedError),
    #[error("unknown provider `{0}`")]
    UnknownProvider(String),
    #[error("the payload is not an object")]
    PayloadNotAnObject,
    /// The payload lacks the field that says what it is (`hook_event_name`, `type`).
    #[error("the payload has no {0}")]
    PayloadWithoutField(&'static str),
}
