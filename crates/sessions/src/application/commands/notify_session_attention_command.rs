use shared::SessionId;

use crate::domain::types::attention_reason::AttentionReason;

/// Tell the user that a session asks for their attention (an OS notification), unless it is
/// the one they are looking at. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifySessionAttentionCommand {
    pub session_id: SessionId,
    pub reason: AttentionReason,
    /// Who asks, when it is one of its subagents.
    pub subagent: Option<AskingSubagent>,
}

/// A subagent whose request waits for the user: what the user knows it by (what it was asked to
/// do, else its type), when known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskingSubagent {
    pub label: Option<String>,
}
