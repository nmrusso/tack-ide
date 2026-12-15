use crate::domain::types::transcript_page::TranscriptPage;

/// Port: where a watched transcript's new lines go (the UI's channel).
pub trait TranscriptLines: Send + Sync {
    /// `false` when nobody listens any more: the watch then stops.
    fn send(&self, page: TranscriptPage) -> bool;
}
