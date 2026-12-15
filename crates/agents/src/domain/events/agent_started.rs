use crate::domain::model::agent_run::AgentRun;

/// A subagent started (or was heard of for the first time). `run` is the subagent after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStarted {
    pub run: AgentRun,
}
