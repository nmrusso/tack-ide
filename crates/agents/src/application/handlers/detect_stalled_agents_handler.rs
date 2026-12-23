use std::sync::Arc;

use crate::application::commands::detect_stalled_agents_command::DetectStalledAgentsCommand;
use crate::application::ports::agent_transcript_reader::AgentTranscriptReader;
use crate::application::services::agent_runs::AgentRuns;

/// Re-evaluates every running subagent with its transcript's last write: publishes
/// `AgentStalled` for the ones now stalled or silent, `AgentUpdated` for the ones running again,
/// `AgentFinished` for a stalled or silent one that Claude recorded as finished (its stop hook
/// never arrived).
/// Returns how many changed.
#[derive(Clone)]
pub struct DetectStalledAgentsHandler {
    runs: AgentRuns,
    transcripts: Arc<dyn AgentTranscriptReader>,
}

impl DetectStalledAgentsHandler {
    pub(crate) fn new(runs: AgentRuns, transcripts: Arc<dyn AgentTranscriptReader>) -> Self {
        Self { runs, transcripts }
    }

    pub fn handle(&self, _command: DetectStalledAgentsCommand) -> usize {
        self.runs.review(self.transcripts.as_ref())
    }
}
