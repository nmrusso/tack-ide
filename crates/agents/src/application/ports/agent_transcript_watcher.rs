use std::path::Path;
use std::sync::Arc;

use crate::application::ports::transcript_lines::TranscriptLines;
use crate::application::ports::transcript_watch::TranscriptWatch;
use crate::domain::types::agent_error::AgentError;

/// Port: follows a subagent transcript as it grows.
pub trait AgentTranscriptWatcher: Send + Sync {
    /// Sends to `lines` every complete line from `from_line` on (`None`: from the current end),
    /// as pages of readable entries, until the returned watch stops or `lines` is gone. The
    /// transcript may not exist yet.
    ///
    /// # Errors
    ///
    /// `AgentError` when the watch cannot be started.
    fn watch(
        &self,
        path: &Path,
        from_line: Option<u32>,
        lines: Arc<dyn TranscriptLines>,
    ) -> Result<Box<dyn TranscriptWatch>, AgentError>;
}
