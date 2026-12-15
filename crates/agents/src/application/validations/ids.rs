//! Ids as the UI sends them.

use shared::SessionId;

use crate::domain::model::agent_id::AgentId;
use crate::domain::types::agent_error::AgentError;

pub(crate) fn session_id(raw: &str) -> Result<SessionId, AgentError> {
    SessionId::parse(raw).map_err(|_| AgentError::InvalidSessionId(raw.to_owned()))
}

pub(crate) fn agent_id(raw: &str) -> Result<AgentId, AgentError> {
    AgentId::parse(raw)
}
