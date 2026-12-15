use crate::domain::model::agent_run::AgentRun;

/// Tell the user that `run` went silent (an OS notification).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifySilentAgentCommand {
    pub run: AgentRun,
}
