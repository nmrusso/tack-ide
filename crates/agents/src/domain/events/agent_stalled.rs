use crate::domain::model::agent_run::AgentRun;

/// A subagent was flagged: `Stalled` on a tool, or `Silent` (the run's status says which). `run` is the subagent after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStalled {
    pub run: AgentRun,
}
