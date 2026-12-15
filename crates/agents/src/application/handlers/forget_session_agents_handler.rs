use crate::application::commands::forget_session_agents_command::ForgetSessionAgentsCommand;
use crate::application::services::agent_runs::AgentRuns;
use crate::application::services::transcript_watches::TranscriptWatches;

/// Drops a closed session's subagents and stops the watches on their transcripts. Nothing is
/// published: the UI drops the session itself. Forgetting a session without subagents does
/// nothing.
#[derive(Clone)]
pub struct ForgetSessionAgentsHandler {
    runs: AgentRuns,
    watches: TranscriptWatches,
}

impl ForgetSessionAgentsHandler {
    pub(crate) fn new(runs: AgentRuns, watches: TranscriptWatches) -> Self {
        Self { runs, watches }
    }

    pub fn handle(&self, command: ForgetSessionAgentsCommand) {
        self.runs.forget(command.session_id);
        self.watches.stop_session(command.session_id);
    }
}
