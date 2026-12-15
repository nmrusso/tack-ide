use std::sync::Arc;

use shared::{OutputFlow, OutputFlows};
use tauri::ipc::Channel;

use crate::application::ports::terminal_output::{TerminalOutput, UNREAD_OUTPUT_LIMIT};
use crate::presentation::commands::terminal_bytes::TerminalBytes;

/// Streams a terminal's output to the UI over the `Channel` it passed to `spawn_terminal`.
///
/// `Channel::send` only queues to the webview, so the wait is the channel's `OutputFlow`: each
/// chunk is sent once the page has taken enough of the earlier ones (`acknowledge_output`).
pub(crate) struct ChannelTerminalOutput {
    channel: Channel<TerminalBytes>,
    flow: Arc<OutputFlow>,
}

impl ChannelTerminalOutput {
    /// Create it as soon as the page's request arrives (`OutputFlows::open`).
    pub(crate) fn new(channel: Channel<TerminalBytes>, flows: &OutputFlows) -> Self {
        let flow = flows.open(channel.id(), UNREAD_OUTPUT_LIMIT);
        Self { channel, flow }
    }
}

impl TerminalOutput for ChannelTerminalOutput {
    fn send(&self, chunk: Vec<u8>) {
        if !self.flow.admit(chunk.len()) {
            return;
        }
        if let Err(error) = self.channel.send(TerminalBytes::new(chunk)) {
            tracing::debug!(%error, "terminal output dropped: the UI channel is gone");
            self.flow.close();
        }
    }

    fn process_ended(&self) {
        self.flow.finish();
    }
}
