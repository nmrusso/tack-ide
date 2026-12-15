use tauri::ipc::Channel;

use crate::application::mappers::transcript_page_view::TranscriptPageView;
use crate::application::ports::transcript_lines::TranscriptLines;
use crate::domain::types::transcript_page::TranscriptPage;

/// Streams a watched transcript's new lines to the UI over the `Channel` it passed to
/// `watch_agent_transcript`.
pub(crate) struct ChannelTranscriptLines {
    channel: Channel<TranscriptPageView>,
}

impl ChannelTranscriptLines {
    pub(crate) fn new(channel: Channel<TranscriptPageView>) -> Self {
        Self { channel }
    }
}

impl TranscriptLines for ChannelTranscriptLines {
    fn send(&self, page: TranscriptPage) -> bool {
        match self.channel.send(TranscriptPageView::from(&page)) {
            Ok(()) => true,
            Err(error) => {
                tracing::debug!(%error, "transcript watch ended: the UI channel is gone");
                false
            }
        }
    }
}
