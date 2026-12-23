use std::path::Path;

use shared::Timestamp;

use crate::domain::types::agent_error::AgentError;
use crate::domain::types::agent_launch::AgentLaunch;
use crate::domain::types::transcript_page::TranscriptPage;
use crate::domain::types::transcript_start::TranscriptStart;

/// Port: reads subagent transcripts (Claude's `agent-<id>.jsonl`) and what Claude records next
/// to them (`agent-<id>.meta.json`).
pub trait AgentTranscriptReader: Send + Sync {
    /// Up to `max_lines` complete lines from `start`, as readable entries. A transcript not
    /// written yet is an empty page.
    ///
    /// # Errors
    ///
    /// `AgentError` when the transcript exists but cannot be read.
    fn read(
        &self,
        path: &Path,
        start: TranscriptStart,
        max_lines: u32,
    ) -> Result<TranscriptPage, AgentError>;

    /// When the transcript was last written; `None` if it does not exist.
    fn last_write(&self, path: &Path) -> Option<Timestamp>;

    /// The `Agent` call that launched the subagent writing `transcript`, as Claude recorded it
    /// next to it; `None` while it is not there (or cannot be read).
    fn launch_of(&self, transcript: &Path) -> Option<AgentLaunch>;

    /// When Claude recorded next to `transcript` that its subagent finished; `None` while it
    /// does not say so (or cannot be read).
    fn finished_at(&self, transcript: &Path) -> Option<Timestamp>;
}
