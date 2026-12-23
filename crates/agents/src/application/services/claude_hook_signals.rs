//! Translates a provider's activity into subagent signals (TECHNICAL.md §3.5 Agents, the hook
//! table): `PreToolUse(Agent)` → a launch request; `PostToolUse(Agent)` → that launch ended,
//! and its subagent too when the answer says `completed`; `PostToolUseFailure(Agent)` → that
//! launch failed; `SubagentStart` → started; tool hooks carrying an `agent_id` (a failed tool too) →
//! that subagent's tools; `SubagentStop` → stopped; `Stop` → the main agent's
//! turn ended; `SessionEnd` → the session ended. Anything else says nothing about subagents.

use std::path::{Path, PathBuf};

use providers::{
    ClaudeAgentAnswer, ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ClaudeToolUse, ProviderActivity,
};
use serde_json::Value;

use crate::domain::model::agent_id::AgentId;
use crate::domain::model::tool_call::ToolCall;
use crate::domain::services::subagent_transcript_path;
use crate::domain::types::agent_ref::AgentRef;
use crate::domain::types::agent_signal::AgentSignal;

pub(crate) fn of(activity: &ProviderActivity) -> Vec<AgentSignal> {
    match activity {
        ProviderActivity::Claude(event) => of_claude(event),
        // Codex has no verified subagent signals (TECHNICAL.md §3.5 Agents).
        ProviderActivity::Codex(_) | ProviderActivity::HookRequestClosed { .. } => Vec::new(),
    }
}

/// The paths a subagent's tool call works on (`ClaudeToolUse::paths`, as the Provider
/// module decoded them); empty for any other activity.
pub(crate) fn subagent_tool_paths(activity: &ProviderActivity) -> Vec<PathBuf> {
    match activity {
        ProviderActivity::Claude(ClaudeHookEvent {
            hook: ClaudeHook::PreToolUse(tool),
            ..
        }) if tool.subagent.is_some() => tool.paths.clone(),
        _ => Vec::new(),
    }
}

fn of_claude(event: &ClaudeHookEvent) -> Vec<AgentSignal> {
    let session_transcript = event.transcript_path.as_deref();
    let agent = |subagent: &ClaudeSubagent| agent_ref(subagent, session_transcript, None);
    let mut signals = Vec::new();
    match &event.hook {
        ClaudeHook::PreToolUse(tool) => {
            if let Some(agent) = tool.subagent.as_ref().and_then(agent) {
                signals.push(AgentSignal::ToolStarted {
                    agent,
                    tool_use_id: tool.tool_use_id.clone(),
                    call: ToolCall::new(&tool.tool_name, &tool.tool_input),
                    worktree: None,
                });
            }
            if tool.launches_subagent() {
                signals.push(launch_requested(tool));
            }
        }
        ClaudeHook::PostToolUse {
            tool,
            agent: answer,
            ..
        } => {
            if let Some(agent) = tool.subagent.as_ref().and_then(agent) {
                signals.push(AgentSignal::ToolFinished {
                    agent,
                    tool_use_id: tool.tool_use_id.clone(),
                    tool_name: tool.tool_name.clone(),
                });
            }
            if let (true, Some(tool_use_id)) = (tool.launches_subagent(), &tool.tool_use_id) {
                signals.push(AgentSignal::LaunchEnded {
                    tool_use_id: tool_use_id.clone(),
                    agent_id: answer
                        .as_ref()
                        .and_then(|answer| answer.agent_id.as_deref())
                        .and_then(|id| AgentId::parse(id).ok()),
                    completed: answer.as_ref().is_some_and(ClaudeAgentAnswer::is_completed),
                });
            }
        }
        ClaudeHook::PostToolUseFailure {
            tool,
            error,
            is_interrupt,
        } => {
            if let Some(agent) = tool.subagent.as_ref().and_then(agent) {
                signals.push(AgentSignal::ToolFinished {
                    agent,
                    tool_use_id: tool.tool_use_id.clone(),
                    tool_name: tool.tool_name.clone(),
                });
            }
            if let (true, Some(tool_use_id)) = (tool.launches_subagent(), &tool.tool_use_id) {
                signals.push(AgentSignal::LaunchFailed {
                    tool_use_id: tool_use_id.clone(),
                    error: error.clone(),
                    interrupted: *is_interrupt,
                });
            }
        }
        ClaudeHook::SubagentStart(subagent) => {
            signals.extend(agent(subagent).map(AgentSignal::Started));
        }
        ClaudeHook::SubagentStop {
            subagent,
            last_assistant_message,
            agent_transcript_path,
        } => {
            let stopped = agent_ref(
                subagent,
                session_transcript,
                agent_transcript_path.as_deref(),
            );
            signals.extend(stopped.map(|agent| AgentSignal::Stopped {
                agent,
                last_message: last_assistant_message.clone(),
            }));
        }
        ClaudeHook::Stop { .. } => signals.push(AgentSignal::TurnEnded),
        ClaudeHook::SessionEnd { .. } => signals.push(AgentSignal::SessionEnded),
        _ => {}
    }
    signals
}

fn launch_requested(tool: &ClaudeToolUse) -> AgentSignal {
    let text = |key: &str| {
        tool.tool_input
            .get(key)
            .and_then(Value::as_str)
            .and_then(named)
    };
    AgentSignal::LaunchRequested {
        tool_use_id: tool.tool_use_id.clone(),
        description: text("description"),
        agent_type: text("subagent_type"),
        by: tool
            .subagent
            .as_ref()
            .and_then(|subagent| AgentId::parse(&subagent.agent_id).ok()),
    }
}

/// The subagent, with its transcript: the one the hook names, else the one derived from the
/// session's transcript. An invalid id is ignored (it could name any file).
fn agent_ref(
    subagent: &ClaudeSubagent,
    session_transcript: Option<&Path>,
    transcript: Option<&Path>,
) -> Option<AgentRef> {
    let id = AgentId::parse(&subagent.agent_id)
        .inspect_err(|error| tracing::debug!(%error, "subagent signal ignored"))
        .ok()?;
    let transcript = transcript
        .map(Path::to_path_buf)
        .or_else(|| session_transcript.map(|session| subagent_transcript_path::of(session, &id)));
    Some(AgentRef {
        id,
        agent_type: subagent.agent_type.as_deref().and_then(named),
        transcript,
        launch: None,
    })
}

/// A name as Claude sends it; a blank one (Claude's own runs report `agent_type: ""`) is none.
fn named(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
