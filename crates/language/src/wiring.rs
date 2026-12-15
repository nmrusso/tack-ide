//! Builds the Language module: the in-memory server repository, the `PATH` locator, the stdio
//! launcher and every handler. The composition root manages `LanguageHandlers` as Tauri state,
//! starts the job that stops servers without open documents (`start_unused_server_check`) once
//! the app is set up, has the servers follow the user's trust (`follow_trust_changes`), calls
//! `release_page` when the webview (re)loads (documents expire) and, when the app exits, stops the
//! job and calls `shutdown` (servers stop).
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), servers can
//! also be found on a given search path (`LanguageHandlers::with_search_path`) and the user's
//! preferences faked (`LanguageHandlers::with_preferences`).

#[cfg(any(test, feature = "test-support"))]
use std::ffi::OsString;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use projects::{ProjectClosed, ProjectOpened, ProjectTrustChanged};
#[cfg(any(test, feature = "test-support"))]
use shared::FixedProcessEnvironment;
use shared::{
    Clock, EventBus, KnownRoots, ProcessEnvironment, RootAllowList, SharedError, TrustedRoots,
};

use crate::application::commands::expire_language_documents_command::ExpireLanguageDocumentsCommand;
use crate::application::commands::stop_all_language_servers_command::StopAllLanguageServersCommand;
use crate::application::handlers::close_language_document_handler::CloseLanguageDocumentHandler;
use crate::application::handlers::connect_language_server_handler::ConnectLanguageServerHandler;
use crate::application::handlers::expire_language_documents_handler::ExpireLanguageDocumentsHandler;
use crate::application::handlers::get_language_server_defaults_handler::GetLanguageServerDefaultsHandler;
use crate::application::handlers::list_language_servers_handler::ListLanguageServersHandler;
use crate::application::handlers::open_language_document_handler::OpenLanguageDocumentHandler;
use crate::application::handlers::send_to_language_server_handler::SendToLanguageServerHandler;
use crate::application::handlers::stop_all_language_servers_handler::StopAllLanguageServersHandler;
use crate::application::handlers::stop_language_server_handler::StopLanguageServerHandler;
use crate::application::handlers::stop_untrusted_language_servers_handler::StopUntrustedLanguageServersHandler;
use crate::application::handlers::stop_unused_language_servers_handler::StopUnusedLanguageServersHandler;
use crate::application::ports::language_server_launcher::LanguageServerLauncher;
use crate::application::ports::language_server_locator::LanguageServerLocator;
use crate::application::ports::language_server_preferences::LanguageServerPreferences;
use crate::application::services::language_server_relays::LanguageServerRelays;
use crate::application::services::language_server_settings::LanguageServerSettings;
use crate::application::services::language_server_starts::LanguageServerStarts;
use crate::application::services::language_server_stopper::LanguageServerStopper;
use crate::domain::model::language_server_catalog::LanguageServerCatalog;
use crate::domain::model::language_server_limits::LanguageServerLimits;
use crate::infrastructure::jobs::unused_language_servers_job::UnusedLanguageServersJob;
use crate::infrastructure::repositories::in_memory_language_server_repository::InMemoryLanguageServerRepository;
use crate::infrastructure::services::module_language_server_preferences::ModuleLanguageServerPreferences;
use crate::infrastructure::services::path_language_server_locator::PathLanguageServerLocator;
use crate::infrastructure::services::stdio_language_server_launcher::StdioLanguageServerLauncher;
use crate::presentation::event_handlers::{
    on_project_closed, on_project_opened, on_project_trust_changed,
};

/// The module's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageConfig {
    /// Language → server map (defaults: TECHNICAL.md §3.5).
    pub catalog: LanguageServerCatalog,
    /// Grace period after a server's last document closes (default 30 s; also how long a
    /// reloaded editor has to open its documents again) and live server limit (default 6).
    pub limits: LanguageServerLimits,
    /// How often the job looks for servers whose grace period ran out.
    pub unused_check_every: Duration,
}

impl LanguageConfig {
    pub const DEFAULT_UNUSED_CHECK_EVERY: Duration = Duration::from_secs(5);
}

impl Default for LanguageConfig {
    fn default() -> Self {
        Self {
            catalog: LanguageServerCatalog::defaults(),
            limits: LanguageServerLimits::default(),
            unused_check_every: Self::DEFAULT_UNUSED_CHECK_EVERY,
        }
    }
}

/// The module's use cases, ready to call from entry points (Tauri commands, the page-load
/// hook, the job, the app's exit). Building them starts nothing (see
/// `start_unused_server_check`).
pub struct LanguageHandlers {
    pub open_language_document: OpenLanguageDocumentHandler,
    pub close_language_document: CloseLanguageDocumentHandler,
    pub connect_language_server: ConnectLanguageServerHandler,
    pub send_to_language_server: SendToLanguageServerHandler,
    pub stop_language_server: StopLanguageServerHandler,
    pub expire_language_documents: ExpireLanguageDocumentsHandler,
    pub stop_unused_language_servers: StopUnusedLanguageServersHandler,
    /// What the user trusts changed (`follow_trust_changes` runs it).
    pub stop_untrusted_language_servers: StopUntrustedLanguageServersHandler,
    pub stop_all_language_servers: StopAllLanguageServersHandler,
    pub list_language_servers: ListLanguageServersHandler,
    /// The built-in language → server table (Settings shows it next to the overrides).
    pub get_language_server_defaults: GetLanguageServerDefaultsHandler,
    roots: RootAllowList,
    settings: LanguageServerSettings,
    unused_check_every: Duration,
}

/// Every port of the module and its settings: what finds servers, what starts them, the clock,
/// the folders the user trusts and the configuration (`LanguageHandlers::with_process_environment` passes the real ones;
/// the tests pass fakes).
pub struct LanguagePorts {
    pub locator: Arc<dyn LanguageServerLocator>,
    pub launcher: Arc<dyn LanguageServerLauncher>,
    pub clock: Arc<dyn Clock>,
    pub trusted_roots: Arc<dyn TrustedRoots>,
    pub config: LanguageConfig,
}

impl LanguageHandlers {
    /// Production: the real locator and launcher over `environment` as it is when a server is
    /// looked up or starts (the user's login-shell environment, resolved after startup: a
    /// desktop launch misses `~/.cargo/bin`, nvm's `node`…, which `#!/usr/bin/env node` servers
    /// need). Servers start from `environment` alone and are found on its `PATH`; those that run
    /// workspace code start only in `trusted_roots`.
    pub fn with_process_environment(
        clock: Arc<dyn Clock>,
        config: LanguageConfig,
        environment: Arc<dyn ProcessEnvironment>,
        trusted_roots: Arc<dyn TrustedRoots>,
    ) -> Self {
        Self::build(LanguagePorts {
            locator: Arc::new(PathLanguageServerLocator::with_environment(
                environment.clone(),
            )),
            launcher: Arc::new(
                StdioLanguageServerLauncher::new().with_process_environment(environment),
            ),
            clock,
            trusted_roots,
            config,
        })
    }

    /// Servers found on `search_path` (a `PATH`-style list) and started with the app's own
    /// environment; tests put fake servers there.
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_search_path(
        clock: Arc<dyn Clock>,
        config: LanguageConfig,
        search_path: impl Into<OsString>,
        trusted_roots: Arc<dyn TrustedRoots>,
    ) -> Self {
        Self::build(LanguagePorts {
            locator: Arc::new(PathLanguageServerLocator::with_environment(Arc::new(
                FixedProcessEnvironment::new(vec![(
                    "PATH".to_owned(),
                    search_path.into().to_string_lossy().into_owned(),
                )]),
            ))),
            launcher: Arc::new(StdioLanguageServerLauncher::new()),
            clock,
            trusted_roots,
            config,
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: LanguagePorts) -> Self {
        let LanguagePorts {
            locator,
            launcher,
            clock,
            trusted_roots,
            config,
        } = ports;
        let roots = RootAllowList::default();
        let settings = LanguageServerSettings::new(config.catalog, config.limits);
        let repository = Arc::new(InMemoryLanguageServerRepository::default());
        let relays = Arc::new(LanguageServerRelays::default());
        let lifecycle = Arc::new(Mutex::new(()));
        let starts = Arc::new(LanguageServerStarts::default());
        let stopper = Arc::new(LanguageServerStopper::new(
            repository.clone(),
            relays.clone(),
            launcher.clone(),
        ));
        let stop_unused_language_servers = StopUnusedLanguageServersHandler::new(
            settings.clone(),
            repository.clone(),
            stopper.clone(),
            clock.clone(),
            lifecycle.clone(),
        );
        let stop_untrusted_language_servers = StopUntrustedLanguageServersHandler::new(
            repository.clone(),
            stopper.clone(),
            trusted_roots.clone(),
            lifecycle.clone(),
        );
        Self {
            open_language_document: OpenLanguageDocumentHandler::new(
                settings.clone(),
                repository.clone(),
                relays.clone(),
                stopper.clone(),
                locator,
                launcher.clone(),
                clock.clone(),
                lifecycle.clone(),
                starts.clone(),
                roots.clone(),
                trusted_roots,
            ),
            close_language_document: CloseLanguageDocumentHandler::new(
                repository.clone(),
                clock.clone(),
                lifecycle.clone(),
            ),
            connect_language_server: ConnectLanguageServerHandler::new(
                repository.clone(),
                relays.clone(),
                clock.clone(),
                lifecycle.clone(),
            ),
            send_to_language_server: SendToLanguageServerHandler::new(
                repository.clone(),
                relays,
                launcher,
                clock.clone(),
                lifecycle.clone(),
            ),
            stop_language_server: StopLanguageServerHandler::new(
                stopper.clone(),
                lifecycle.clone(),
            ),
            expire_language_documents: ExpireLanguageDocumentsHandler::new(
                settings.clone(),
                repository.clone(),
                clock,
                lifecycle.clone(),
            ),
            stop_unused_language_servers,
            stop_untrusted_language_servers,
            stop_all_language_servers: StopAllLanguageServersHandler::new(
                stopper, lifecycle, starts,
            ),
            list_language_servers: ListLanguageServersHandler::new(repository),
            get_language_server_defaults: GetLanguageServerDefaultsHandler::new(settings.clone()),
            roots,
            settings,
            unused_check_every: config.unused_check_every,
        }
    }

    /// Stops the servers whose grace ran out, checked every `unused_check_every` of the
    /// configuration, on a thread of its own until the returned job stops (or is dropped).
    /// Call once.
    ///
    /// # Errors
    ///
    /// The OS error when the job's thread cannot be started.
    pub fn start_unused_server_check(&self) -> io::Result<UnusedServerCheck> {
        UnusedLanguageServersJob::start(
            self.stop_unused_language_servers.clone(),
            self.unused_check_every,
        )
        .map(|job| UnusedServerCheck { job })
    }

    /// From now on, the servers that run workspace code stop in a folder that is no longer trusted:
    /// the user took the trust back, or opened or closed a project and another one, or none,
    /// decides about the folder. Call once, after the app is set up.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime.
    pub fn follow_trust_changes(
        &self,
        trust_changed: &dyn EventBus<ProjectTrustChanged>,
        opened: &dyn EventBus<ProjectOpened>,
        closed: &dyn EventBus<ProjectClosed>,
    ) -> Result<(), SharedError> {
        on_project_trust_changed::start(
            trust_changed.subscribe(),
            self.stop_untrusted_language_servers.clone(),
        )?;
        on_project_opened::start(
            opened.subscribe(),
            self.stop_untrusted_language_servers.clone(),
        )?;
        on_project_closed::start(
            closed.subscribe(),
            self.stop_untrusted_language_servers.clone(),
        )?;
        Ok(())
    }

    /// The LSP idle grace and the language → server overrides of Settings apply, read on every
    /// use (the next server that starts or stops follows a change). The live server limit
    /// stays the configured one.
    #[must_use]
    pub fn reading_settings_from(self, settings: &settings::wiring::SettingsHandlers) -> Self {
        self.following(Arc::new(ModuleLanguageServerPreferences::new(
            settings.clone(),
        )))
    }

    /// `reading_settings_from` with any `LanguageServerPreferences` (tests use a fake).
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn with_preferences(self, preferences: Arc<dyn LanguageServerPreferences>) -> Self {
        self.following(preferences)
    }

    fn following(self, preferences: Arc<dyn LanguageServerPreferences>) -> Self {
        self.settings.follow(preferences);
        self
    }

    /// From now on servers only start in `known` roots (open projects' and live sessions'
    /// folders); until then in any absolute folder.
    pub fn restrict_roots_to(&self, known: Arc<dyn KnownRoots>) {
        self.roots.restrict_to(known);
    }

    /// A (re)loaded page's editor holds no document: the previous page's expire (a server whose
    /// documents are not opened again stops after its grace period).
    pub fn release_page(&self) {
        self.expire_language_documents
            .handle(ExpireLanguageDocumentsCommand);
    }

    /// The app's exit: every language server's process group ends (`shutdown` + `exit`, killed
    /// after a grace period). Blocking.
    pub fn shutdown(&self) {
        self.stop_all_language_servers
            .handle(StopAllLanguageServersCommand);
    }
}

/// The running unused-server check (`start_unused_server_check`).
pub struct UnusedServerCheck {
    job: UnusedLanguageServersJob,
}

impl UnusedServerCheck {
    /// Ends the job and waits for a check under way. Idempotent.
    pub fn stop(&self) {
        self.job.stop();
    }
}
