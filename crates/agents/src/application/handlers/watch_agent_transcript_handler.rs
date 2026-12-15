use std::sync::Arc;

use crate::application::commands::watch_agent_transcript_command::WatchAgentTranscriptCommand;
use crate::application::ports::agent_transcript_watcher::AgentTranscriptWatcher;
use crate::application::ports::transcript_lines::TranscriptLines;
use crate::application::services::agent_runs::AgentRuns;
use crate::application::services::transcript_watches::TranscriptWatches;
use crate::application::validations::ids::{agent_id, session_id};
use crate::domain::types::agent_error::AgentError;

/// Streams a subagent's transcript to `lines` as it grows; a previous watch of the same
/// subagent is replaced.
#[derive(Clone)]
pub struct WatchAgentTranscriptHandler {
    runs: AgentRuns,
    watcher: Arc<dyn AgentTranscriptWatcher>,
    watches: TranscriptWatches,
}

impl WatchAgentTranscriptHandler {
    pub(crate) fn new(
        runs: AgentRuns,
        watcher: Arc<dyn AgentTranscriptWatcher>,
        watches: TranscriptWatches,
    ) -> Self {
        Self {
            runs,
            watcher,
            watches,
        }
    }

    pub fn handle(
        &self,
        command: WatchAgentTranscriptCommand,
        lines: Arc<dyn TranscriptLines>,
    ) -> Result<(), AgentError> {
        let session_id = session_id(&command.session_id)?;
        let agent_id = agent_id(&command.agent_id)?;
        let run = self.runs.find(session_id, &agent_id)?;
        let path = run
            .transcript()
            .ok_or_else(|| AgentError::NoTranscript(agent_id.clone()))?;
        let watch = self.watcher.watch(path, command.from_line, lines)?;
        self.watches.replace(session_id, agent_id, watch);
        Ok(())
    }
}
