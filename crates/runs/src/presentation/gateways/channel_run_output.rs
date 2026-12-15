use std::sync::Arc;

use shared::{OutputFlow, OutputFlows};
use tauri::ipc::Channel;
use terminals::{TerminalBytes, UNREAD_OUTPUT_LIMIT};

use crate::application::ports::run_output::RunOutput;

/// Streams a run's output to the UI over the `Channel` it passed to `attach_run_output`, each
/// chunk once the page has taken enough of the earlier ones (the channel's `OutputFlow`,
/// `acknowledge_output`).
pub(crate) struct ChannelRunOutput {
    channel: Channel<TerminalBytes>,
    flow: Arc<OutputFlow>,
}

impl ChannelRunOutput {
    /// Create it as soon as the page's request arrives (`OutputFlows::open`).
    pub(crate) fn new(channel: Channel<TerminalBytes>, flows: &OutputFlows) -> Self {
        let flow = flows.open(channel.id(), UNREAD_OUTPUT_LIMIT);
        Self { channel, flow }
    }
}

impl RunOutput for ChannelRunOutput {
    fn send(&self, chunk: Vec<u8>) {
        if !self.flow.admit(chunk.len()) {
            return;
        }
        if let Err(error) = self.channel.send(TerminalBytes::new(chunk)) {
            tracing::debug!(%error, "run output dropped: the UI channel is gone");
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
