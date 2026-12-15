use std::error::Error;
use std::io;

use shared::SessionId;
use thiserror::Error;

use crate::domain::model::agent_id::AgentId;

/// Everything that can go wrong in the Agents module (inputs, lookups and its ports). A port's
/// failure keeps its cause (`source()`), not repeated in `Display` (render both with
/// `shared::error_chain`).
#[derive(Debug, Error)]
pub enum AgentError {
    #[error("invalid session id `{0}`")]
    InvalidSessionId(String),
    #[error("invalid agent id `{0}`")]
    InvalidAgentId(String),
    #[error("agent {agent} of session {session} not found")]
    AgentNotFound { session: SessionId, agent: AgentId },
    #[error("agent {agent} of session {session} is still running")]
    AgentStillRunning { session: SessionId, agent: AgentId },
    #[error("agent {0} has no known transcript")]
    NoTranscript(AgentId),
    #[error("cannot read the transcript")]
    TranscriptUnreadable(#[source] io::Error),
    /// The watcher could not start; the cause is the watcher's own error.
    #[error("cannot watch the transcript")]
    WatchFailed(#[source] Box<dyn Error + Send + Sync>),
}
