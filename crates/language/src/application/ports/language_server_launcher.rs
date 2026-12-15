use std::sync::Arc;

use crate::application::ports::language_server_listener::LanguageServerListener;
use crate::domain::model::language_server::{LanguageServer, LanguageServerId};
use crate::domain::types::language_error::LanguageError;

/// Port: runs language server processes over stdio JSON-RPC (`Content-Length` framing).
///
/// None of these calls blocks on the server: messages are queued to a writer thread, its output
/// is pushed to the listener from a reader thread and its exit is reported once.
pub trait LanguageServerLauncher: Send + Sync {
    /// Starts `server.binary()` with its spec's args in its root, in its own process group.
    ///
    /// # Errors
    ///
    /// `Process` when the server cannot be started.
    fn start(
        &self,
        server: &LanguageServer,
        listener: Arc<dyn LanguageServerListener>,
    ) -> Result<(), LanguageError>;

    /// Queues one JSON-RPC message (body only; the launcher adds the framing).
    ///
    /// # Errors
    ///
    /// `NotRunning` when the server is gone; `Process` when the message cannot be queued.
    fn send(&self, id: LanguageServerId, message: &str) -> Result<(), LanguageError>;

    /// Closes the server's input once the queued messages are written; if the process has not
    /// exited after a grace period, kills its whole process group. Returns at once.
    fn stop(&self, id: LanguageServerId);

    /// `stop` for every server, but **waits** until they are gone (bounded by the grace period),
    /// including those a `stop` is still ending. Used when the app exits. Returns how many it
    /// ended.
    fn stop_all(&self) -> usize;
}
