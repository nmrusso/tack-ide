//! Agents module (TECHNICAL.md §3.5 Agents, R17): the subagents each Claude session launches,
//! what they are doing and since when, their transcripts, and stall detection.
//!
//! - Signals: every session's activity (`providers::ActivityReported`, Claude hooks) goes through
//!   an event handler to `RecordAgentActivity`. `PreToolUse(Agent)` is a pending launch (its
//!   description); `SubagentStart` starts an `AgentRun` and takes the launch Claude recorded in
//!   `agent-<id>.meta.json` (else, a guess: the oldest pending launch of its type); the
//!   subagent's own `PreToolUse`/`PostToolUse`/`PostToolUseFailure` set its current tool (input
//!   summarized) and count; `SubagentStop` ends it `Done`; a failed `Agent` call fails it;
//!   `SessionEnd` fails what still runs.
//!   A launch from inside a subagent makes a nested run.
//! - Stalls: a job runs `DetectStalledAgents` every 15 s. A tool running longer than N (5 min)
//!   → `Stalled` with that tool; no tool, no hook and no transcript write (mtime) for M (3 min)
//!   → `Silent`, which also shows an OS notification (texts from the UI's translations).
//! - Waiting for the user: the Inbox module tells which subagents have a pending request
//!   (`MarkWaitingAgents`) → `Waiting`, which wins over both and stops their clocks until the answer.
//! - Working again: a `SubagentStart` or a tool start of an ended subagent (Claude resumed it)
//!   makes it run again, also one the user cleared.
//! - Transcripts: `<projects>/<project>/<session>/subagents/agent-<id>.jsonl`, derived from the
//!   hooks' `transcript_path`; read in pages or followed live (`notify` + a 1 s poll), as
//!   readable entries (text, tool use, tool result cut, anything else raw).
//! - Worktrees: a subagent's tool call whose paths (`ClaudeToolUse::paths`, decoded by the
//!   Provider module) fall in a worktree of its session's project (`SessionWorktrees`, over the
//!   Project module's `FindContainingWorktree`, most recent match) makes that worktree its `activeWorktree` (an `agents-changed` update).
//! - A closed session (`sessions::SessionClosed`) drops its subagents (`ForgetSessionAgents`).
//! - The user clears ended subagents from the lists (`DismissAgent`, `DismissFinishedAgents`,
//!   `AgentDismissed`); running ones cannot be cleared. A `SubagentStop` of a subagent never
//!   heard of, with no type and no `agent-<id>.meta.json`, is Claude's own run (a conversation
//!   compaction), not a subagent: ignored.
//! - Every change is an `AgentEvent` on one bus and reaches the UI as `AgentsChangedEvent`
//!   (`agents-changed`). State is in memory.
//!
//! Contract: the events, ports, commands/queries, views, the domain types they name, the Tauri
//! commands and `wiring`. The commands only the module's own event handlers and stall job send
//! (`DetectStalledAgents`, `EndSessionAgents`, `ForgetSessionAgents`, `NotifySilentAgent`) are
//! exported only with the `test-support` feature.

mod application;
mod domain;
mod infrastructure;
mod presentation;
pub mod wiring;

#[cfg(any(test, feature = "test-support"))]
pub use application::commands::detect_stalled_agents_command::DetectStalledAgentsCommand;
pub use application::commands::dismiss_agent_command::DismissAgentCommand;
pub use application::commands::dismiss_finished_agents_command::DismissFinishedAgentsCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::end_session_agents_command::EndSessionAgentsCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::forget_session_agents_command::ForgetSessionAgentsCommand;
pub use application::commands::mark_waiting_agents_command::MarkWaitingAgentsCommand;
#[cfg(any(test, feature = "test-support"))]
pub use application::commands::notify_silent_agent_command::NotifySilentAgentCommand;
pub use application::commands::record_agent_activity_command::RecordAgentActivityCommand;
pub use application::commands::set_agent_notification_texts_command::SetAgentNotificationTextsCommand;
pub use application::commands::unwatch_agent_transcript_command::UnwatchAgentTranscriptCommand;
pub use application::commands::unwatch_all_agent_transcripts_command::UnwatchAllAgentTranscriptsCommand;
pub use application::commands::watch_agent_transcript_command::WatchAgentTranscriptCommand;
pub use application::mappers::agent_run_view::AgentRunView;
pub use application::mappers::agent_status_view::AgentStatusView;
pub use application::ports::agent_transcript_reader::AgentTranscriptReader;
pub use application::ports::agent_transcript_watcher::AgentTranscriptWatcher;
pub use application::ports::session_worktrees::SessionWorktrees;
pub use application::ports::silence_notifier::SilenceNotifier;
pub use application::ports::stall_thresholds_source::StallThresholdsSource;
pub use application::ports::transcript_lines::TranscriptLines;
pub use application::ports::transcript_watch::TranscriptWatch;
pub use application::queries::find_session_agents_query::FindSessionAgentsQuery;
pub use application::queries::list_session_agents_query::ListSessionAgentsQuery;
pub use application::queries::read_agent_transcript_query::ReadAgentTranscriptQuery;
pub use domain::events::agent_event::AgentEvent;
pub use domain::model::agent_id::AgentId;
pub use domain::model::tool_call::ToolCall;
pub use domain::types::agent_error::AgentError;
pub use domain::types::agent_launch::AgentLaunch;
pub use domain::types::silence_notice::SilenceNotice;
pub use domain::types::stall_thresholds::StallThresholds;
pub use domain::types::transcript_entry::TranscriptEntry;
pub use domain::types::transcript_page::TranscriptPage;
pub use domain::types::transcript_start::TranscriptStart;
pub use domain::types::waiting_agent::WaitingAgent;
pub use presentation::commands::agent_command_error::AgentCommandError;
pub use presentation::commands::dismiss_agent::dismiss_agent;
pub use presentation::commands::dismiss_finished_agents::dismiss_finished_agents;
pub use presentation::commands::list_session_agents::list_session_agents;
pub use presentation::commands::read_agent_transcript::read_agent_transcript;
pub use presentation::commands::unwatch_agent_transcript::unwatch_agent_transcript;
pub use presentation::commands::watch_agent_transcript::watch_agent_transcript;
