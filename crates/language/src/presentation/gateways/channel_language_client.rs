use std::sync::Arc;

use shared::{OutputFlow, OutputFlows};
use tauri::ipc::Channel;

use crate::application::ports::language_client::LanguageClient;
use crate::presentation::gateways::language_server_output::LanguageServerOutput;

/// How much of one server's messages may wait for the editor; past it the server blocks on its
/// own output. Room for several of the largest ordinary answers (a completion list or the
/// symbols of a workspace take some MiB) and for the thousands of diagnostics a server sends
/// after indexing; a single larger message still goes when nothing else is unread.
const UNREAD_MESSAGES_LIMIT: usize = 8 * 1024 * 1024;

/// Streams a server's messages and exit to the editor over the `Channel` it passed to
/// `connect_language_server`, each message once the page has taken enough of the earlier ones
/// (the channel's `OutputFlow`, `acknowledge_output`).
pub(crate) struct ChannelLanguageClient {
    channel: Channel<LanguageServerOutput>,
    flow: Arc<OutputFlow>,
}

impl ChannelLanguageClient {
    /// Create it as soon as the page's request arrives (`OutputFlows::open`).
    pub(crate) fn new(channel: Channel<LanguageServerOutput>, flows: &OutputFlows) -> Self {
        let flow = flows.open(channel.id(), UNREAD_MESSAGES_LIMIT);
        Self { channel, flow }
    }

    fn send(&self, admitted: bool, output: LanguageServerOutput) {
        if !admitted {
            return;
        }
        if let Err(error) = self.channel.send(output) {
            tracing::debug!(%error, "language server output dropped: the UI channel is gone");
            self.flow.close();
        }
    }
}

impl LanguageClient for ChannelLanguageClient {
    fn message(&self, message: String) {
        self.send(
            self.flow.admit(message.len()),
            LanguageServerOutput::Message { message },
        );
    }

    fn reply(&self, message: String) {
        self.send(
            self.flow.admit_now(message.len()),
            LanguageServerOutput::Message { message },
        );
    }

    fn server_ending(&self) {
        self.flow.finish();
    }

    fn exited(&self, exit_code: Option<i32>) {
        self.send(
            self.flow.admit_now(0),
            LanguageServerOutput::ended(exit_code),
        );
    }

    fn release(&self) {
        self.flow.close();
    }
}
