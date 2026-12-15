use crate::domain::events::agent_dismissed::AgentDismissed;
use crate::domain::events::agent_finished::AgentFinished;
use crate::domain::events::agent_stalled::AgentStalled;
use crate::domain::events::agent_started::AgentStarted;
use crate::domain::events::agent_updated::AgentUpdated;
use crate::domain::events::agent_waiting::AgentWaiting;
use crate::domain::model::agent_run::AgentRun;

/// Every change of a subagent, on one bus so subscribers see them in the order they happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentEvent {
    Started(AgentStarted),
    Updated(AgentUpdated),
    Waiting(AgentWaiting),
    Stalled(AgentStalled),
    Finished(AgentFinished),
    Dismissed(AgentDismissed),
}

impl AgentEvent {
    pub(crate) fn started(run: &AgentRun) -> Self {
        Self::Started(AgentStarted { run: run.clone() })
    }

    pub(crate) fn updated(run: &AgentRun) -> Self {
        Self::Updated(AgentUpdated { run: run.clone() })
    }

    pub(crate) fn waiting(run: &AgentRun) -> Self {
        Self::Waiting(AgentWaiting { run: run.clone() })
    }

    pub(crate) fn stalled(run: &AgentRun) -> Self {
        Self::Stalled(AgentStalled { run: run.clone() })
    }

    pub(crate) fn finished(run: &AgentRun) -> Self {
        Self::Finished(AgentFinished { run: run.clone() })
    }

    pub(crate) fn dismissed(run: &AgentRun) -> Self {
        Self::Dismissed(AgentDismissed { run: run.clone() })
    }

    /// The subagent after the change.
    pub fn run(&self) -> &AgentRun {
        match self {
            Self::Started(event) => &event.run,
            Self::Updated(event) => &event.run,
            Self::Waiting(event) => &event.run,
            Self::Stalled(event) => &event.run,
            Self::Finished(event) => &event.run,
            Self::Dismissed(event) => &event.run,
        }
    }

    /// `started`, `updated`, `waiting`, `stalled`, `finished` or `dismissed`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Started(_) => "started",
            Self::Updated(_) => "updated",
            Self::Waiting(_) => "waiting",
            Self::Stalled(_) => "stalled",
            Self::Finished(_) => "finished",
            Self::Dismissed(_) => "dismissed",
        }
    }

    /// A subagent just went silent: the user should hear about it.
    pub fn is_silence(&self) -> bool {
        matches!(self, Self::Stalled(event) if event.run.is_silent())
    }
}
