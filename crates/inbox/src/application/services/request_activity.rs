use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudeToolUse, HookRequestId, HookWaitEnd,
    ProviderActivity,
};

use crate::domain::model::pending_request::HookRequest;
use crate::domain::types::finished_tool_call::FinishedToolCall;
use crate::domain::types::request_signal::RequestSignal;
use crate::domain::types::requesting_agent::RequestingAgent;

/// What a provider's activity means for pending requests:
///
/// | Activity | Meaning |
/// | -------- | ------- |
/// | `PermissionRequest` whose hook waits (`awaiting`) | a request (one that does not wait is answered in the terminal only: ignored) |
/// | `PostToolUse` / `PostToolUseFailure` | `ToolFinished` (by the main agent or the subagent named) |
/// | `PreToolUse` | `ToolStarted` (by the main agent or the subagent named) |
/// | `HookRequestClosed` | its hook ended |
/// | `Stop` | `TurnEnded` (the main agent's) |
/// | `SubagentStop` | `SubagentStopped` |
/// | `SessionEnd` | `SessionEnded`, except `clear` / `logout` / `resume` (the CLI keeps running) |
/// | anything else, Codex `notify` | nothing |
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RequestActivity {
    Asked(HookRequest),
    Signal(RequestSignal),
    /// The hook of a request ended without the app's decision.
    HookClosed(HookRequestId, HookWaitEnd),
    Nothing,
}

impl RequestActivity {
    pub(crate) fn of(reported: &ActivityReported) -> Self {
        match &reported.activity {
            ProviderActivity::Claude(event) => Self::of_claude(reported, event),
            ProviderActivity::HookRequestClosed { request, end } => {
                Self::HookClosed(request.clone(), *end)
            }
            ProviderActivity::Codex(_) => Self::Nothing,
        }
    }

    fn of_claude(reported: &ActivityReported, event: &ClaudeHookEvent) -> Self {
        let finished = |tool: &ClaudeToolUse| {
            Self::Signal(RequestSignal::ToolFinished(FinishedToolCall {
                agent_id: tool.subagent.as_ref().map(|agent| agent.agent_id.clone()),
                tool_name: tool.tool_name.clone(),
                tool_input: tool.tool_input.clone(),
                fired: reported.fired,
            }))
        };
        match &event.hook {
            ClaudeHook::PermissionRequest(request) => match &request.awaiting {
                Some(hook) => Self::Asked(HookRequest {
                    session_id: reported.session_id,
                    hook: hook.clone(),
                    agent: request.subagent.as_ref().map(|agent| RequestingAgent {
                        agent_id: agent.agent_id.clone(),
                        agent_type: agent.agent_type.clone(),
                        description: None,
                    }),
                    tool_name: request.tool_name.clone(),
                    tool_input: request.tool_input.clone(),
                    suggestions: request.suggestions.clone(),
                    cwd: event.cwd.clone(),
                    received_at: reported.at,
                    fired: reported.fired,
                }),
                None => Self::Nothing,
            },
            ClaudeHook::PreToolUse(tool) => Self::Signal(RequestSignal::ToolStarted {
                agent_id: tool.subagent.as_ref().map(|agent| agent.agent_id.clone()),
            }),
            ClaudeHook::PostToolUse { tool, .. } | ClaudeHook::PostToolUseFailure { tool, .. } => {
                finished(tool)
            }
            ClaudeHook::Stop { .. } => Self::Signal(RequestSignal::TurnEnded),
            ClaudeHook::SubagentStop { subagent, .. } => {
                Self::Signal(RequestSignal::SubagentStopped {
                    agent_id: subagent.agent_id.clone(),
                })
            }
            ClaudeHook::SessionEnd { reason } => match reason.as_deref() {
                Some("clear" | "logout" | "resume") => Self::Nothing,
                _ => Self::Signal(RequestSignal::SessionEnded),
            },
            _ => Self::Nothing,
        }
    }
}
