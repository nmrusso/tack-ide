use crate::domain::model::agent_run::AgentRun;

/// A subagent ended: `Done` or `Failed` (the run's status says which). `run` is the subagent after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentFinished {
    pub run: AgentRun,
}
