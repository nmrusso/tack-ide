use std::collections::VecDeque;
use std::path::Path;

use shared::Timestamp;

use crate::application::ports::agent_transcript_reader::AgentTranscriptReader;
use crate::domain::services::subagent_transcript_path;
use crate::domain::types::agent_error::AgentError;
use crate::domain::types::agent_launch::AgentLaunch;
use crate::domain::types::transcript_entry::TranscriptEntry;
use crate::domain::types::transcript_page::TranscriptPage;
use crate::domain::types::transcript_start::TranscriptStart;
use crate::infrastructure::mappers::agent_meta_mapper;
use crate::infrastructure::mappers::transcript_line_mapper;
use crate::infrastructure::services::jsonl_cursor::{JsonlCursor, ReadLimit};
use crate::infrastructure::services::transcript_file;

/// `AgentTranscriptReader` over Claude's JSONL files; the last write is the file's mtime; the
/// launch and the end come from the `agent-<id>.meta.json` next to the transcript.
#[derive(Debug, Default)]
pub(crate) struct JsonlAgentTranscriptReader;

impl JsonlAgentTranscriptReader {
    /// A `.meta.json` holds a few short fields; a larger one is not read.
    const MAX_META_BYTES: u64 = 1024 * 1024;

    /// What `read` finds in the `.meta.json` next to `transcript`; `None` when it is not there
    /// or not readable.
    fn from_meta<T>(
        transcript: &Path,
        read: impl Fn(&str) -> Result<T, serde_json::Error>,
    ) -> Option<T> {
        let meta = subagent_transcript_path::meta_of(transcript);
        let text = transcript_file::read_text(&meta, Self::MAX_META_BYTES).ok()?;
        read(&text)
            .inspect_err(|error| tracing::debug!(%error, path = %meta.display(), "meta unreadable"))
            .ok()
    }

    fn page_from(path: &Path, from: u32, max_lines: u32) -> std::io::Result<TranscriptPage> {
        let mut cursor = JsonlCursor::at_line(path, from)?;
        let from_line = cursor.line();
        let mut entries = Vec::new();
        cursor.advance(path, ReadLimit::Page(max_lines), |line, text| {
            entries.extend(transcript_line_mapper::entries(line, text));
        })?;
        Ok(TranscriptPage {
            from_line,
            next_line: cursor.line(),
            entries,
        })
    }

    fn tail(path: &Path, max_lines: u32) -> std::io::Result<TranscriptPage> {
        let keep = usize::try_from(max_lines).unwrap_or(usize::MAX);
        let mut last: VecDeque<(u32, String)> = VecDeque::new();
        let mut cursor = JsonlCursor::default();
        let mut kept_bytes = 0;
        cursor.advance(path, ReadLimit::All, |line, text| {
            if keep == 0 {
                return;
            }
            last.push_back((line, text.to_owned()));
            kept_bytes += text.len();
            while last.len() > keep || (last.len() > 1 && kept_bytes > JsonlCursor::MAX_PAGE_BYTES)
            {
                kept_bytes -= last.pop_front().map_or(0, |(_, text)| text.len());
            }
        })?;
        let from_line = last
            .front()
            .map_or_else(|| cursor.line(), |(line, _)| *line);
        let entries: Vec<TranscriptEntry> = last
            .iter()
            .flat_map(|(line, text)| transcript_line_mapper::entries(*line, text))
            .collect();
        Ok(TranscriptPage {
            from_line,
            next_line: cursor.line(),
            entries,
        })
    }
}

impl AgentTranscriptReader for JsonlAgentTranscriptReader {
    fn read(
        &self,
        path: &Path,
        start: TranscriptStart,
        max_lines: u32,
    ) -> Result<TranscriptPage, AgentError> {
        let page = match start {
            TranscriptStart::Line(from) => Self::page_from(path, from, max_lines),
            TranscriptStart::Tail => Self::tail(path, max_lines),
        };
        page.map_err(AgentError::TranscriptUnreadable)
    }

    fn last_write(&self, path: &Path) -> Option<Timestamp> {
        let modified = std::fs::metadata(path).ok()?.modified().ok()?;
        Some(Timestamp::from_system_time(modified))
    }

    fn launch_of(&self, transcript: &Path) -> Option<AgentLaunch> {
        Self::from_meta(transcript, agent_meta_mapper::launch).flatten()
    }

    fn finished_at(&self, transcript: &Path) -> Option<Timestamp> {
        // Its time is taken first: a record written meanwhile is never dated later than it says.
        let written = self.last_write(&subagent_transcript_path::meta_of(transcript))?;
        Self::from_meta(transcript, agent_meta_mapper::finished)?.then_some(written)
    }
}
