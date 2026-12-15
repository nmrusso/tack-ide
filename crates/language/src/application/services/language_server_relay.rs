use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::ports::language_client::LanguageClient;
use crate::application::ports::language_server_listener::LanguageServerListener;
use crate::application::services::language_server_relays::LanguageServerRelays;
use crate::domain::model::handshake::Handshake;
use crate::domain::model::language_server::LanguageServerId;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;
use crate::domain::types::client_message_route::ClientMessageRoute;

/// Connects one server to the editor client attached to it: passes the server's messages on
/// (watching the `initialize` handshake), answers a repeated `initialize` itself, and forgets
/// the server when its process ends by itself. Until a client connects, what the server says
/// is dropped.
pub(crate) struct LanguageServerRelay {
    id: LanguageServerId,
    client: Mutex<Option<Arc<dyn LanguageClient>>>,
    handshake: Mutex<Handshake>,
    /// Set once the bridge is stopping the server: its last messages (the answer to the
    /// bridge's own `shutdown`) do not reach the editor; its exit still does.
    stopping: AtomicBool,
    /// Set (under the lifecycle lock) once its process ended by itself.
    exited: AtomicBool,
    repository: Arc<dyn LanguageServerRepository>,
    relays: Arc<LanguageServerRelays>,
    lifecycle: Arc<Mutex<()>>,
}

impl LanguageServerRelay {
    pub(crate) fn new(
        id: LanguageServerId,
        repository: Arc<dyn LanguageServerRepository>,
        relays: Arc<LanguageServerRelays>,
        lifecycle: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            id,
            client: Mutex::new(None),
            handshake: Mutex::new(Handshake::default()),
            stopping: AtomicBool::new(false),
            exited: AtomicBool::new(false),
            repository,
            relays,
            lifecycle,
        }
    }

    /// From now on the server talks to `client` (the previous one gets nothing more).
    pub(crate) fn attach(&self, client: Arc<dyn LanguageClient>) {
        let previous = self.client.lock_unpoisoned().replace(client);
        if let Some(previous) = previous {
            previous.release();
        }
    }

    /// Whether a message from the editor goes on to the server; a repeated `initialize` is
    /// answered here instead.
    pub(crate) fn passes_to_server(&self, message: &str) -> bool {
        let route = self
            .handshake
            .lock_unpoisoned()
            .route_client_message(message);
        match route {
            ClientMessageRoute::Forward => true,
            ClientMessageRoute::Reply(reply) => {
                if let Some(client) = self.client() {
                    client.reply(reply);
                }
                false
            }
            ClientMessageRoute::Drop => false,
        }
    }

    /// The bridge stops the server: its messages are dropped from now on, and one that waits for
    /// the editor goes on (the server must be read to answer its `shutdown`).
    pub(crate) fn stop_forwarding(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        self.process_ended();
    }

    /// Whether its process already ended by itself. Read under the lifecycle lock, it tells a
    /// server still being registered that its exit came first.
    pub(crate) fn has_exited(&self) -> bool {
        self.exited.load(Ordering::SeqCst)
    }

    fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::SeqCst)
    }

    fn client(&self) -> Option<Arc<dyn LanguageClient>> {
        self.client.lock_unpoisoned().clone()
    }
}

impl LanguageServerListener for LanguageServerRelay {
    fn received(&self, message: String) {
        if self.is_stopping() {
            return;
        }
        self.handshake
            .lock_unpoisoned()
            .observe_server_message(&message);
        match self.client() {
            Some(client) => client.message(message),
            None => {
                tracing::debug!(server_id = %self.id, "message before any client connected dropped");
            }
        }
    }

    fn process_ended(&self) {
        if let Some(client) = self.client() {
            client.server_ending();
        }
    }

    fn exited(&self, exit_code: Option<i32>) {
        if !self.is_stopping() {
            // Exited by itself (crash, or the editor sent `exit`): forget it, so the next
            // request starts a new one. A stopped server was already forgotten.
            let _lifecycle = self.lifecycle.lock_unpoisoned();
            self.exited.store(true, Ordering::SeqCst);
            self.repository.remove(self.id);
            self.relays.remove(self.id);
        }
        tracing::info!(server_id = %self.id, ?exit_code, "language server exited");
        if let Some(client) = self.client() {
            client.exited(exit_code);
        }
    }
}
