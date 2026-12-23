use std::sync::Arc;

use providers::HookStamp;

use crate::application::commands::record_agent_activity_command::RecordAgentActivityCommand;
use crate::application::ports::agent_transcript_reader::AgentTranscriptReader;
use crate::application::ports::session_worktrees::SessionWorktrees;
use crate::application::services::agent_runs::AgentRuns;
use crate::application::services::claude_hook_signals;

/// Applies a session's reported activity to its subagents; publishes `AgentStarted`,
/// `AgentUpdated` or `AgentFinished` for what changed. A report whose hook fired before the
/// last one applied to the session (frames can arrive out of order) is stale: only the end of a
/// subagent that did not work after it still counts. Activity that says nothing about
/// subagents changes nothing. A subagent's launch is the one Claude recorded next to its
/// transcript when it is there (read until found), else a guess by type. A subagent's tool call
/// working in a worktree of its session's project (the most recent of its paths in one, as the
/// Project module tells through `SessionWorktrees`) makes that worktree the subagent's active
/// one.
#[derive(Clone)]
pub struct RecordAgentActivityHandler {
    runs: AgentRuns,
    transcripts: Arc<dyn AgentTranscriptReader>,
    worktrees: Arc<dyn SessionWorktrees>,
}

impl RecordAgentActivityHandler {
    pub(crate) fn new(
        runs: AgentRuns,
        transcripts: Arc<dyn AgentTranscriptReader>,
        worktrees: Arc<dyn SessionWorktrees>,
    ) -> Self {
        Self {
            runs,
            transcripts,
            worktrees,
        }
    }

    pub fn handle(&self, command: RecordAgentActivityCommand) {
        let reported = command.activity;
        let mut signals = claude_hook_signals::of(&reported.activity);
        let paths = claude_hook_signals::subagent_tool_paths(&reported.activity);
        if !paths.is_empty()
            && let Some(worktree) = self
                .worktrees
                .worktree_containing(reported.session_id, &paths)
        {
            for signal in &mut signals {
                signal.attribute_to(&worktree);
            }
        }
        if !signals.is_empty() {
            // Unstamped (an older hook): ordered by arrival.
            let order = reported.fired.unwrap_or(HookStamp {
                fired_at: reported.at,
                seq: 0,
            });
            self.runs.record(
                reported.session_id,
                signals,
                (reported.at, order),
                |transcript| self.transcripts.launch_of(transcript),
            );
        }
    }
}
