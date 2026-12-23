use std::path::PathBuf;

use crate::domain::types::claude_agent_answer::ClaudeAgentAnswer;
use crate::domain::types::claude_permission_request::ClaudePermissionRequest;
use crate::domain::types::claude_subagent::ClaudeSubagent;
use crate::domain::types::claude_tool_use::ClaudeToolUse;

/// What a Claude hook reported, by hook event (`hook_event_name`). Only the fields the app uses
/// are kept; everything else in the payload is ignored.
///
/// Recorded payloads of `claude 2.1.346`: `crates/providers/tests/fixtures/claude-2.1.346/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaudeHook {
    /// `source`: `startup`, `resume`, `clear` or `compact`.
    SessionStart {
        source: Option<String>,
    },
    /// The user sent a prompt.
    UserPromptSubmit,
    /// A tool is about to run.
    PreToolUse(ClaudeToolUse),
    /// A tool finished; `duration_ms` as Claude measured it. `agent`: what an `Agent` call
    /// answered (`None` for any other tool, or when its answer is not readable).
    PostToolUse {
        tool: ClaudeToolUse,
        duration_ms: Option<u64>,
        agent: Option<ClaudeAgentAnswer>,
    },
    /// A tool failed (an error, or the user interrupted it: `is_interrupt`).
    PostToolUseFailure {
        tool: ClaudeToolUse,
        error: Option<String>,
        is_interrupt: bool,
    },
    /// The CLI asks the user whether a tool call may run (its prompt shows meanwhile,
    /// except a background subagent's).
    PermissionRequest(ClaudePermissionRequest),
    /// Claude needs the user. `notification_type` e.g. `permission_prompt`, `idle_prompt`.
    Notification {
        message: Option<String>,
        notification_type: Option<String>,
    },
    /// The main agent finished its turn; `last_assistant_message` is its answer.
    Stop {
        last_assistant_message: Option<String>,
    },
    SubagentStart(ClaudeSubagent),
    SubagentStop {
        subagent: ClaudeSubagent,
        last_assistant_message: Option<String>,
        agent_transcript_path: Option<PathBuf>,
    },
    /// `reason`: e.g. `clear`, `logout`, `prompt_input_exit`, `other`.
    SessionEnd {
        reason: Option<String>,
    },
    /// A hook event this version of the app does not know (a newer Claude).
    Other {
        event_name: String,
    },
}

impl ClaudeHook {
    /// The hook events the app subscribes to with `--settings`, by their Claude names.
    pub const SUBSCRIBED_EVENTS: [&'static str; 11] = [
        "SessionStart",
        "UserPromptSubmit",
        "PreToolUse",
        "PostToolUse",
        "PostToolUseFailure",
        "PermissionRequest",
        "Notification",
        "Stop",
        "SubagentStart",
        "SubagentStop",
        "SessionEnd",
    ];

    /// The hook whose run may wait for the app's decision.
    pub const PERMISSION_REQUEST: &'static str = "PermissionRequest";

    /// The subagent the hook fired in, when its payload names one (`agent_id`): its tool
    /// calls, its permission requests, its start and its stop. `None` for the main agent's.
    pub fn subagent(&self) -> Option<&ClaudeSubagent> {
        match self {
            Self::PreToolUse(tool)
            | Self::PostToolUse { tool, .. }
            | Self::PostToolUseFailure { tool, .. } => tool.subagent.as_ref(),
            Self::PermissionRequest(request) => request.subagent.as_ref(),
            Self::SubagentStart(subagent) | Self::SubagentStop { subagent, .. } => Some(subagent),
            Self::SessionStart { .. }
            | Self::UserPromptSubmit
            | Self::Notification { .. }
            | Self::Stop { .. }
            | Self::SessionEnd { .. }
            | Self::Other { .. } => None,
        }
    }

    /// The Claude name of the hook event (`PreToolUse`…).
    pub fn event_name(&self) -> &str {
        match self {
            Self::SessionStart { .. } => "SessionStart",
            Self::UserPromptSubmit => "UserPromptSubmit",
            Self::PreToolUse(_) => "PreToolUse",
            Self::PostToolUse { .. } => "PostToolUse",
            Self::PostToolUseFailure { .. } => "PostToolUseFailure",
            Self::PermissionRequest(_) => Self::PERMISSION_REQUEST,
            Self::Notification { .. } => "Notification",
            Self::Stop { .. } => "Stop",
            Self::SubagentStart(_) => "SubagentStart",
            Self::SubagentStop { .. } => "SubagentStop",
            Self::SessionEnd { .. } => "SessionEnd",
            Self::Other { event_name } => event_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_subscribed_event_has_its_own_variant() {
        let known = [
            ClaudeHook::SessionStart { source: None },
            ClaudeHook::UserPromptSubmit,
            ClaudeHook::PreToolUse(tool()),
            ClaudeHook::PostToolUse {
                tool: tool(),
                duration_ms: None,
                agent: None,
            },
            ClaudeHook::PostToolUseFailure {
                tool: tool(),
                error: None,
                is_interrupt: false,
            },
            ClaudeHook::PermissionRequest(ClaudePermissionRequest {
                tool_name: "Bash".to_owned(),
                tool_input: serde_json::Value::Null,
                suggestions: Vec::new(),
                permission_mode: None,
                subagent: None,
                awaiting: None,
            }),
            ClaudeHook::Notification {
                message: None,
                notification_type: None,
            },
            ClaudeHook::Stop {
                last_assistant_message: None,
            },
            ClaudeHook::SubagentStart(subagent()),
            ClaudeHook::SubagentStop {
                subagent: subagent(),
                last_assistant_message: None,
                agent_transcript_path: None,
            },
            ClaudeHook::SessionEnd { reason: None },
        ];

        let names: Vec<&str> = known.iter().map(ClaudeHook::event_name).collect();
        assert_eq!(names, ClaudeHook::SUBSCRIBED_EVENTS);
    }

    #[test]
    fn an_unknown_event_keeps_its_name() {
        let other = ClaudeHook::Other {
            event_name: "PreCompact".to_owned(),
        };
        assert_eq!(other.event_name(), "PreCompact");
    }

    #[test]
    fn a_hook_names_the_subagent_it_fired_in_when_its_payload_carries_an_agent_id() {
        let in_subagent = ClaudeToolUse {
            subagent: Some(subagent()),
            ..tool()
        };
        let request = |subagent| {
            ClaudeHook::PermissionRequest(ClaudePermissionRequest {
                tool_name: "Bash".to_owned(),
                tool_input: serde_json::Value::Null,
                suggestions: Vec::new(),
                permission_mode: None,
                subagent,
                awaiting: None,
            })
        };
        let fired_in_subagent = [
            ClaudeHook::PreToolUse(in_subagent.clone()),
            ClaudeHook::PostToolUse {
                tool: in_subagent.clone(),
                duration_ms: None,
                agent: None,
            },
            ClaudeHook::PostToolUseFailure {
                tool: in_subagent,
                error: None,
                is_interrupt: false,
            },
            request(Some(subagent())),
            ClaudeHook::SubagentStart(subagent()),
            ClaudeHook::SubagentStop {
                subagent: subagent(),
                last_assistant_message: None,
                agent_transcript_path: None,
            },
        ];
        let of_the_main_agent = [
            ClaudeHook::PreToolUse(tool()),
            request(None),
            ClaudeHook::UserPromptSubmit,
            ClaudeHook::Stop {
                last_assistant_message: None,
            },
            ClaudeHook::SessionStart { source: None },
        ];

        for hook in &fired_in_subagent {
            assert_eq!(hook.subagent(), Some(&subagent()), "{hook:?}");
        }
        for hook in &of_the_main_agent {
            assert_eq!(hook.subagent(), None, "{hook:?}");
        }
    }

    fn tool() -> ClaudeToolUse {
        ClaudeToolUse {
            tool_name: "Bash".to_owned(),
            tool_use_id: None,
            tool_input: serde_json::Value::Null,
            subagent: None,
            paths: Vec::new(),
        }
    }

    fn subagent() -> ClaudeSubagent {
        ClaudeSubagent {
            agent_id: "a1".to_owned(),
            agent_type: None,
        }
    }
}
