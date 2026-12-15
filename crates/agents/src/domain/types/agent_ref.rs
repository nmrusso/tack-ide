use std::path::PathBuf;

use crate::domain::model::agent_id::AgentId;
use crate::domain::types::agent_launch::AgentLaunch;

/// A subagent as a signal names it: its id, its type when known (`general-purpose`…), where
/// its transcript is (`<session>/subagents/agent-<id>.jsonl`), when known, and the launch
/// Claude recorded for it, once read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRef {
    pub id: AgentId,
    pub agent_type: Option<String>,
    pub transcript: Option<PathBuf>,
    pub launch: Option<AgentLaunch>,
}
