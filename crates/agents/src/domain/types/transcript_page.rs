use crate::domain::types::transcript_entry::TranscriptEntry;

/// Entries read from lines `from_line..next_line` of a transcript (0-based, complete lines
/// only). Reading on from `next_line` continues exactly after it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TranscriptPage {
    pub from_line: u32,
    pub next_line: u32,
    pub entries: Vec<TranscriptEntry>,
}
