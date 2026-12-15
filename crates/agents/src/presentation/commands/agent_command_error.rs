use serde::Serialize;

use crate::domain::types::agent_error::AgentError;

shared::command_error!(
    /// What an agents command rejects with, for the UI: `{ kind, message }`.
    AgentCommandError,
    AgentErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AgentErrorKind {
    /// The request itself is wrong (id format).
    InvalidInput,
    /// No such subagent in that session.
    NotFound,
    /// The subagent is still running (it cannot be cleared).
    StillRunning,
    /// The subagent's transcript is not known.
    NoTranscript,
    /// The transcript could not be read or watched.
    Transcript,
    /// The command's background task broke.
    Internal,
}

/// Expected answers, not failures: a subagent whose transcript is not known yet, or one that
/// started running again before it was cleared.
impl shared::CommandFailureKind for AgentErrorKind {
    fn is_expected(&self) -> bool {
        matches!(self, Self::NoTranscript | Self::StillRunning)
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<AgentError> for AgentCommandError {
    fn from(error: AgentError) -> Self {
        let kind = match &error {
            AgentError::InvalidSessionId(_) | AgentError::InvalidAgentId(_) => {
                AgentErrorKind::InvalidInput
            }
            AgentError::AgentNotFound { .. } => AgentErrorKind::NotFound,
            AgentError::AgentStillRunning { .. } => AgentErrorKind::StillRunning,
            AgentError::NoTranscript(_) => AgentErrorKind::NoTranscript,
            AgentError::TranscriptUnreadable(_) | AgentError::WatchFailed(_) => {
                AgentErrorKind::Transcript
            }
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
