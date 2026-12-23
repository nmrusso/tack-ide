//! Use cases of the Agents module against in-memory fakes of its ports
//! (`AgentTranscriptReader`, `AgentTranscriptWatcher`, `TranscriptLines`, `SilenceNotifier`),
//! fed with Claude hooks shaped like the recorded `claude 2.1.346` payloads.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

mod agent_runs;
mod detect_stalled_agents;
mod dismiss_agents;
mod end_session_agents;
mod errors;
mod fakes;
mod find_session_agents;
mod forget_session_agents;
mod mark_waiting_agents;
mod notify_silent_agent;
mod read_agent_transcript;
mod record_agent_activity;
mod resumed_agents;
mod unreported_ends;
mod watch_agent_transcript;
mod worktree_attribution;
