use std::sync::{Arc, Mutex};

use shared::{MutexExt, TrustedRoots};

use crate::application::commands::stop_untrusted_language_servers_command::StopUntrustedLanguageServersCommand;
use crate::application::services::language_server_stopper::LanguageServerStopper;
use crate::domain::model::language_server::LanguageServerId;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;

/// Stops every server that runs workspace code in a folder the user does not trust (any more),
/// with or without open documents. The others go on. A server still starting is not its concern:
/// `OpenLanguageDocumentHandler` asks again once it registered it.
///
/// Blocking (asking about a folder may run git, outside the lifecycle lock); `Clone` so the event
/// handler can own it.
#[derive(Clone)]
pub struct StopUntrustedLanguageServersHandler {
    repository: Arc<dyn LanguageServerRepository>,
    stopper: Arc<LanguageServerStopper>,
    trusted: Arc<dyn TrustedRoots>,
    lifecycle: Arc<Mutex<()>>,
}

impl StopUntrustedLanguageServersHandler {
    pub(crate) fn new(
        repository: Arc<dyn LanguageServerRepository>,
        stopper: Arc<LanguageServerStopper>,
        trusted: Arc<dyn TrustedRoots>,
        lifecycle: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            stopper,
            trusted,
            lifecycle,
        }
    }

    /// Returns how many servers it stopped.
    pub fn handle(&self, _command: StopUntrustedLanguageServersCommand) -> usize {
        let untrusted = self.untrusted_servers();
        let _lifecycle = self.lifecycle.lock_unpoisoned();
        untrusted
            .into_iter()
            .filter(|id| {
                tracing::info!(server_id = %id, "stopping a language server in an untrusted folder");
                // Only fails for a server gone meanwhile.
                self.stopper.stop(*id).is_ok()
            })
            .count()
    }

    /// The live servers that need trust and do not have it. May run git: never called under the
    /// lifecycle lock.
    fn untrusted_servers(&self) -> Vec<LanguageServerId> {
        self.repository
            .all()
            .into_iter()
            .filter(|server| server.spec().runs_workspace_code())
            .filter(|server| !self.trusted.trusts(server.root().as_path()))
            .map(|server| server.id())
            .collect()
    }
}
