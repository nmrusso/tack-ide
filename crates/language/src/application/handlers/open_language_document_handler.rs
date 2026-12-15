use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use shared::{Clock, RootAllowList, TrustedRoots};

use crate::application::commands::open_language_document_command::OpenLanguageDocumentCommand;
use crate::application::mappers::ensured_language_server_view::EnsuredLanguageServerView;
use crate::application::mappers::language_server_view::LanguageServerView;
use crate::application::ports::language_server_launcher::LanguageServerLauncher;
use crate::application::ports::language_server_locator::LanguageServerLocator;
use crate::application::services::language_server_relay::LanguageServerRelay;
use crate::application::services::language_server_relays::LanguageServerRelays;
use crate::application::services::language_server_settings::LanguageServerSettings;
use crate::application::services::language_server_starts::{
    LanguageServerStarts, StartLease, StartOutcome, StartTurn,
};
use crate::application::services::language_server_stopper::LanguageServerStopper;
use crate::domain::model::document_path::DocumentPath;
use crate::domain::model::language_id::LanguageId;
use crate::domain::model::language_server::{LanguageServer, LanguageServerId};
use crate::domain::model::language_server_spec::LanguageServerSpec;
use crate::domain::model::server_key::ServerKey;
use crate::domain::model::server_root::ServerRoot;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;
use crate::domain::types::language_error::LanguageError;

/// Registers a document the editor opened on the server for its language in its root: reuses
/// the live server for (root, server), or locates the program and starts it — stopping the
/// least recently used servers if the limit would be exceeded. A missing server is reported
/// with its install command; nothing is ever installed. A server that runs workspace code is
/// neither looked up nor started in a folder the user does not trust (`Untrusted`).
///
/// Blocking (looks the program up, forks and execs): async entry points run it on a blocking
/// thread, which is why it is `Clone`. The lookup and the start run outside the lifecycle lock,
/// so the other servers stay usable meanwhile; concurrent opens of one (root, server) share a
/// single start.
#[derive(Clone)]
pub struct OpenLanguageDocumentHandler {
    settings: LanguageServerSettings,
    repository: Arc<dyn LanguageServerRepository>,
    relays: Arc<LanguageServerRelays>,
    stopper: Arc<LanguageServerStopper>,
    locator: Arc<dyn LanguageServerLocator>,
    launcher: Arc<dyn LanguageServerLauncher>,
    clock: Arc<dyn Clock>,
    lifecycle: Arc<Mutex<()>>,
    starts: Arc<LanguageServerStarts>,
    roots: RootAllowList,
    trusted: Arc<dyn TrustedRoots>,
}

impl OpenLanguageDocumentHandler {
    #[expect(clippy::too_many_arguments, reason = "built once, by `wiring`")]
    pub(crate) fn new(
        settings: LanguageServerSettings,
        repository: Arc<dyn LanguageServerRepository>,
        relays: Arc<LanguageServerRelays>,
        stopper: Arc<LanguageServerStopper>,
        locator: Arc<dyn LanguageServerLocator>,
        launcher: Arc<dyn LanguageServerLauncher>,
        clock: Arc<dyn Clock>,
        lifecycle: Arc<Mutex<()>>,
        starts: Arc<LanguageServerStarts>,
        roots: RootAllowList,
        trusted: Arc<dyn TrustedRoots>,
    ) -> Self {
        Self {
            settings,
            repository,
            relays,
            stopper,
            locator,
            launcher,
            clock,
            lifecycle,
            starts,
            roots,
            trusted,
        }
    }

    pub fn handle(
        &self,
        command: OpenLanguageDocumentCommand,
    ) -> Result<EnsuredLanguageServerView, LanguageError> {
        let root = ServerRoot::new(command.root)?;
        if !self.roots.allows(root.as_path()) {
            return Err(LanguageError::UnknownRoot(
                root.as_path().display().to_string(),
            ));
        }
        let language = LanguageId::new(&command.language_id)?;
        let document = DocumentPath::new(command.path)?;
        let catalog = self.settings.catalog();
        let Some(spec) = catalog.spec_for(&language) else {
            return Ok(EnsuredLanguageServerView::Unsupported {
                language_id: language.to_string(),
            });
        };
        let key = ServerKey::new(root, spec);
        loop {
            if !self.may_run(spec, &key) {
                tracing::info!(language = %language, program = spec.program(), "language server not started: the folder is not trusted");
                return Ok(untrusted(&language, spec));
            }
            // Only the lookup and the reservation hold the lock: locating and starting may be
            // slow (a login shell's `PATH`, fork/exec) and must not stall the other servers.
            let turn = {
                let _lifecycle = self.lock_lifecycle();
                if let Some(mut server) = self.repository.find_by_key(&key) {
                    server.open_document(document, self.clock.now());
                    self.repository.save(server.clone());
                    return Ok(EnsuredLanguageServerView::Ready {
                        server: LanguageServerView::from(&server),
                        started: false,
                    });
                }
                self.starts.take_turn(&key)
            };
            match turn {
                StartTurn::Lead(lease) => {
                    return self.start(lease, &key, spec, &language, document);
                }
                StartTurn::Join(pending) => match pending.wait() {
                    // Registered by now (unless it already exited): look it up again.
                    StartOutcome::Started => {}
                    StartOutcome::NotInstalled => return Ok(not_installed(&language, spec)),
                    StartOutcome::Failed(error) => return Err(error),
                },
                StartTurn::Closed => return Err(LanguageError::ShuttingDown),
            }
        }
    }

    /// Locates and starts the server for `key` outside the lifecycle lock, then registers it
    /// under the lock, stopping the least recently used servers if the limit would be exceeded.
    fn start(
        &self,
        lease: StartLease<'_>,
        key: &ServerKey,
        spec: &LanguageServerSpec,
        language: &LanguageId,
        document: DocumentPath,
    ) -> Result<EnsuredLanguageServerView, LanguageError> {
        let Some(binary) = self.locator.locate(spec.program()) else {
            tracing::info!(language = %language, program = spec.program(), "language server not installed");
            lease.finish(StartOutcome::NotInstalled);
            return Ok(not_installed(language, spec));
        };
        let now = self.clock.now();
        let mut server = LanguageServer::started(
            LanguageServerId::new(),
            key.root().clone(),
            spec.clone(),
            binary,
            now,
        );
        server.open_document(document, now);
        let id = server.id();
        let relay = Arc::new(LanguageServerRelay::new(
            id,
            self.repository.clone(),
            self.relays.clone(),
            self.lifecycle.clone(),
        ));
        if let Err(error) = self.launcher.start(&server, relay.clone()) {
            tracing::warn!(server = spec.name(), %error, "language server failed to start");
            lease.finish(StartOutcome::Failed(error.clone()));
            return Err(error);
        }

        self.register(&server, relay);
        lease.finish(StartOutcome::Started);
        // The trust may have been taken back while it started, and the stop that follows (over
        // the registered servers) have missed it.
        if !self.may_run(spec, key) {
            tracing::info!(server_id = %id, "the folder is not trusted any more: stopping its language server");
            let _lifecycle = self.lock_lifecycle();
            self.stopper.stop(id).ok();
            return Ok(untrusted(language, spec));
        }
        Ok(EnsuredLanguageServerView::Ready {
            server: LanguageServerView::from(&server),
            started: true,
        })
    }

    /// Whether `spec` may run in the root of `key`: it only reads the workspace, or the user
    /// trusts it. May block: never called under the lifecycle lock.
    fn may_run(&self, spec: &LanguageServerSpec, key: &ServerKey) -> bool {
        !spec.runs_workspace_code() || self.trusted.trusts(key.root().as_path())
    }

    /// Keeps a server that just started, unless it already exited, stopping the least recently
    /// used ones if the limit would be exceeded.
    fn register(&self, server: &LanguageServer, relay: Arc<LanguageServerRelay>) {
        let (id, name) = (server.id(), server.spec().name());
        let _lifecycle = self.lock_lifecycle();
        // Its exit is handled under the lock too: either it finds the server registered and
        // forgets it, or it already happened and the server is never registered.
        if relay.has_exited() {
            tracing::info!(server_id = %id, server = name, "language server exited while starting");
            return;
        }
        for evicted in self
            .settings
            .limits()
            .to_evict_for_one_more(&self.repository.all())
        {
            tracing::info!(server_id = %evicted, "stopping the least recently used language server");
            self.stopper.stop(evicted).ok();
        }
        self.repository.save(server.clone());
        self.relays.insert(id, relay);
        tracing::info!(
            server_id = %id,
            server = name,
            root = %server.root().as_path().display(),
            "language server started"
        );
    }

    fn lock_lifecycle(&self) -> MutexGuard<'_, ()> {
        self.lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn untrusted(language: &LanguageId, spec: &LanguageServerSpec) -> EnsuredLanguageServerView {
    EnsuredLanguageServerView::Untrusted {
        language_id: language.to_string(),
        program: spec.program().to_owned(),
    }
}

fn not_installed(language: &LanguageId, spec: &LanguageServerSpec) -> EnsuredLanguageServerView {
    EnsuredLanguageServerView::NotInstalled {
        language_id: language.to_string(),
        program: spec.program().to_owned(),
        install_command: spec.install_command().to_owned(),
    }
}
