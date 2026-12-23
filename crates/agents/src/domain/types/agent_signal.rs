use std::path::PathBuf;

use crate::domain::model::agent_id::AgentId;
use crate::domain::model::tool_call::ToolCall;
use crate::domain::types::agent_ref::AgentRef;

/// What a session's CLI reported about its subagents, independent of how it reported it (Claude
/// hooks are translated into these).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentSignal {
    /// The `Agent` tool is about to run: a subagent is about to be launched. `by` is the subagent
    /// that calls it (`None`: the main agent).
    LaunchRequested {
        tool_use_id: Option<String>,
        description: Option<String>,
        agent_type: Option<String>,
        by: Option<AgentId>,
    },
    /// The `Agent` tool call `tool_use_id` returned. `completed`: its answer says that the
    /// subagent it launched ended (`agent_id`, when it names it); otherwise that one goes on in
    /// the background, or nothing is known of it.
    LaunchEnded {
        tool_use_id: String,
        agent_id: Option<AgentId>,
        completed: bool,
    },
    /// The `Agent` tool call `tool_use_id` failed (`error`), or the user interrupted it: the
    /// subagent it launched is gone.
    LaunchFailed {
        tool_use_id: String,
        error: Option<String>,
        interrupted: bool,
    },
    /// A subagent started.
    Started(AgentRef),
    /// A subagent is about to run a tool. `worktree`: the worktree of the session's project
    /// the call works in, when it works in one (TECHNICAL.md §3.5 Project, "Work delegated to
    /// a worktree").
    ToolStarted {
        agent: AgentRef,
        tool_use_id: Option<String>,
        call: ToolCall,
        worktree: Option<PathBuf>,
    },
    /// A subagent's tool returned.
    ToolFinished {
        agent: AgentRef,
        tool_use_id: Option<String>,
        tool_name: String,
    },
    /// A subagent finished, with its last message.
    Stopped {
        agent: AgentRef,
        last_message: Option<String>,
    },
    /// The main agent ended its turn: launches it requested that never started will not.
    TurnEnded,
    /// The CLI session ended: whatever still runs in it is gone.
    SessionEnded,
}

impl AgentSignal {
    /// A tool call it names works in `worktree` (any other signal is left as it is).
    pub fn attribute_to(&mut self, worktree: &std::path::Path) {
        if let Self::ToolStarted { worktree: slot, .. } = self {
            *slot = Some(worktree.to_path_buf());
        }
    }

    /// The subagent it names, if it names one.
    pub const fn agent(&self) -> Option<&AgentRef> {
        match self {
            Self::Started(agent)
            | Self::ToolStarted { agent, .. }
            | Self::ToolFinished { agent, .. }
            | Self::Stopped { agent, .. } => Some(agent),
            Self::LaunchRequested { .. }
            | Self::LaunchEnded { .. }
            | Self::LaunchFailed { .. }
            | Self::TurnEnded
            | Self::SessionEnded => None,
        }
    }

    /// `agent`, to change it (its recorded launch, once read).
    pub fn agent_mut(&mut self) -> Option<&mut AgentRef> {
        match self {
            Self::Started(agent)
            | Self::ToolStarted { agent, .. }
            | Self::ToolFinished { agent, .. }
            | Self::Stopped { agent, .. } => Some(agent),
            Self::LaunchRequested { .. }
            | Self::LaunchEnded { .. }
            | Self::LaunchFailed { .. }
            | Self::TurnEnded
            | Self::SessionEnded => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent(id: &str) -> AgentRef {
        AgentRef {
            id: AgentId::parse(id).expect("a valid id"),
            agent_type: None,
            transcript: None,
            launch: None,
        }
    }

    #[test]
    fn a_signal_names_the_subagent_it_is_about() {
        let started = AgentSignal::Started(agent("a1"));
        let stopped = AgentSignal::Stopped {
            agent: agent("a2"),
            last_message: None,
        };

        assert_eq!(started.agent().map(|agent| agent.id.as_str()), Some("a1"));
        assert_eq!(stopped.agent().map(|agent| agent.id.as_str()), Some("a2"));
        assert!(AgentSignal::TurnEnded.agent().is_none());
        assert!(
            AgentSignal::LaunchEnded {
                tool_use_id: "toolu_1".to_owned(),
                agent_id: None,
                completed: false,
            }
            .agent()
            .is_none()
        );
    }
}
