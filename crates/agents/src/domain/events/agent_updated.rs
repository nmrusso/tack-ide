use crate::domain::model::agent_run::AgentRun;

/// A subagent started or finished a tool, or runs again after a stall or a silence. `run` is the subagent after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentUpdated {
    pub run: AgentRun,
}
