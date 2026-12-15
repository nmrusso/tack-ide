use serde::Serialize;

use crate::application::mappers::transcript_entry_view::TranscriptEntryView;
use crate::domain::types::transcript_page::TranscriptPage;

/// Entries of transcript lines `fromLine..nextLine` (0-based). Read or watch on from `nextLine`
/// to continue right after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptPageView {
    pub from_line: u32,
    pub next_line: u32,
    pub entries: Vec<TranscriptEntryView>,
}

impl From<&TranscriptPage> for TranscriptPageView {
    fn from(page: &TranscriptPage) -> Self {
        Self {
            from_line: page.from_line,
            next_line: page.next_line,
            entries: page.entries.iter().map(TranscriptEntryView::from).collect(),
        }
    }
}
