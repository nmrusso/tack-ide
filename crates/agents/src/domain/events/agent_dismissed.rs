use crate::domain::model::agent_run::AgentRun;

/// The user cleared an ended subagent from the lists. `run` is the subagent after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentDismissed {
    pub run: AgentRun,
}
