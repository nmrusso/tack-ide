use shared::Timestamp;

use crate::domain::model::tool_call::ToolCall;

/// Where a subagent stands.
///
/// - `Running`: active, nothing wrong.
/// - `Waiting`: it asked the user something (a permission, a question) at `since` and has no
///   answer yet: nothing else is wrong with it, whatever its tool's time.
/// - `Stalled`: one tool has been running longer than the threshold (`tool` since `since`).
/// - `Silent`: no tool running, and no hook nor transcript write since `since`, for longer than
///   the threshold.
/// - `Done`: finished (`SubagentStop`).
/// - `Failed`: gone without finishing (`reason`), e.g. its session ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentStatus {
    Running,
    Waiting { since: Timestamp },
    Stalled { tool: ToolCall, since: Timestamp },
    Silent { since: Timestamp },
    Done,
    Failed { reason: String },
}

impl AgentStatus {
    /// The same state for the user: same variant and, when stalled, the same tool. A `Silent`
    /// (or `Waiting`) whose `since` moved is the same state (it is not reported again).
    pub fn same_state(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Stalled { tool, since }, Self::Stalled { tool: t, since: s }) => {
                tool == t && since == s
            }
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str) -> ToolCall {
        ToolCall {
            name: name.to_owned(),
            summary: String::new(),
        }
    }

    #[test]
    fn a_silent_status_whose_since_moved_is_the_same_state() {
        let earlier = AgentStatus::Silent {
            since: Timestamp::from_millis(1),
        };
        let later = AgentStatus::Silent {
            since: Timestamp::from_millis(2),
        };
        assert!(earlier.same_state(&later));
    }

    #[test]
    fn a_stall_on_another_tool_is_another_state() {
        let at = Timestamp::from_millis(1);
        let bash = AgentStatus::Stalled {
            tool: tool("Bash"),
            since: at,
        };
        let read = AgentStatus::Stalled {
            tool: tool("Read"),
            since: at,
        };
        assert!(!bash.same_state(&read));
        assert!(bash.same_state(&bash.clone()));
        assert!(!AgentStatus::Running.same_state(&AgentStatus::Done));
    }
}
