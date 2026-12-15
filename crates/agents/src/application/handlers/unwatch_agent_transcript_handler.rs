use crate::application::commands::unwatch_agent_transcript_command::UnwatchAgentTranscriptCommand;
use crate::application::services::transcript_watches::TranscriptWatches;
use crate::application::validations::ids::{agent_id, session_id};
use crate::domain::types::agent_error::AgentError;

/// Stops streaming a subagent's transcript; stopping one not watched does nothing.
#[derive(Clone)]
pub struct UnwatchAgentTranscriptHandler {
    watches: TranscriptWatches,
}

impl UnwatchAgentTranscriptHandler {
    pub(crate) fn new(watches: TranscriptWatches) -> Self {
        Self { watches }
    }

    pub fn handle(&self, command: UnwatchAgentTranscriptCommand) -> Result<(), AgentError> {
        let session_id = session_id(&command.session_id)?;
        let agent_id = agent_id(&command.agent_id)?;
        self.watches.stop(session_id, agent_id);
        Ok(())
    }
}
