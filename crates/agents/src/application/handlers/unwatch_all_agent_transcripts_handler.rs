use crate::application::commands::unwatch_all_agent_transcripts_command::UnwatchAllAgentTranscriptsCommand;
use crate::application::services::transcript_watches::TranscriptWatches;

/// Stops every transcript watch at once (the app is exiting); returns how many there were.
#[derive(Clone)]
pub struct UnwatchAllAgentTranscriptsHandler {
    watches: TranscriptWatches,
}

impl UnwatchAllAgentTranscriptsHandler {
    pub(crate) fn new(watches: TranscriptWatches) -> Self {
        Self { watches }
    }

    pub fn handle(&self, _command: UnwatchAllAgentTranscriptsCommand) -> usize {
        self.watches.stop_all()
    }
}
