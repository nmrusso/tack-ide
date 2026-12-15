use std::sync::Arc;

use shared::{OutputFlow, OutputFlows};
use tauri::ipc::Channel;
use terminals::{TerminalBytes, UNREAD_OUTPUT_LIMIT};

use crate::application::ports::session_output::SessionOutput;

/// Streams a session's terminal output to the UI over the `Channel` it passed to
/// `create_session` / `restart_session` / `restore_session` / `attach_session_output`, each
/// chunk once the page has taken enough of the earlier ones (the channel's `OutputFlow`,
/// `acknowledge_output`).
pub(crate) struct ChannelSessionOutput {
    channel: Channel<TerminalBytes>,
    flow: Arc<OutputFlow>,
}

impl ChannelSessionOutput {
    /// Create it as soon as the page's request arrives (`OutputFlows::open`).
    pub(crate) fn new(channel: Channel<TerminalBytes>, flows: &OutputFlows) -> Self {
        let flow = flows.open(channel.id(), UNREAD_OUTPUT_LIMIT);
        Self { channel, flow }
    }
}

impl SessionOutput for ChannelSessionOutput {
    fn send(&self, chunk: Vec<u8>) {
        if !self.flow.admit(chunk.len()) {
            return;
        }
        if let Err(error) = self.channel.send(TerminalBytes::new(chunk)) {
            tracing::debug!(%error, "session output dropped: the UI channel is gone");
            self.flow.close();
        }
    }

    fn process_ended(&self) {
        self.flow.finish();
    }

    fn release(&self) {
        self.flow.close();
    }
}
