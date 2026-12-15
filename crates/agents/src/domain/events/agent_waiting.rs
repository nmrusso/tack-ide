use crate::domain::model::agent_run::AgentRun;

/// A subagent started waiting for the user's answer. `run` is the subagent after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentWaiting {
    pub run: AgentRun,
}
