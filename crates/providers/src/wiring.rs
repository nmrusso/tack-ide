//! Builds the Provider module: the binary locator on the user's `PATH`, the Codex rollout
//! locator, the lookup of Claude's conversations and every handler. The composition root manages
//! `ProviderHandlers` as Tauri state; other modules (Sessions) receive it, or its handlers, to
//! plan launches and discover session ids.
//!
//! Activity (TECHNICAL.md §3.5 Provider, Status): the composition root starts a `HookListener`
//! on `default_hook_socket_path()`, publishing on its `EventBus<ActivityReported>`; consumers
//! get `activity_source(bus)`. With the listener up and `tack-hook` found, the handlers are
//! built with its `ActivityHook` so Claude sessions report their hooks; `stop` on exit. The
//! listener's `decisions()` answers the hooks that wait for the app (`PermissionRequest`).
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), the ports
//! have test defaults (`ProviderPorts::with_defaults`).

#[cfg(unix)]
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use shared::{Clock, EventBus, ProcessEnvironment};

use crate::application::handlers::list_provider_models_handler::ListProviderModelsHandler;
use crate::application::handlers::list_providers_handler::ListProvidersHandler;
use crate::application::handlers::locate_provider_session_handler::LocateProviderSessionHandler;
use crate::application::handlers::plan_launch_handler::PlanLaunchHandler;
use crate::domain::events::activity_reported::ActivityReported;
use crate::domain::model::activity_hook::ActivityHook;
use crate::domain::services::activity_source::ActivitySource;
use crate::domain::services::binary_locator::BinaryLocator;
use crate::domain::services::claude_conversation_locator::ClaudeConversationLocator;
use crate::domain::services::hook_decisions::HookDecisions;
use crate::domain::services::hook_settings_file::HookSettingsFile;
use crate::domain::services::model_catalog::ModelCatalog;
use crate::domain::services::provider_session_locator::ProviderSessionLocator;
use crate::infrastructure::mappers::{hook_envelope_mapper, hook_reply_mapper};
use crate::infrastructure::services::bus_activity_source::BusActivitySource;
use crate::infrastructure::services::claude_projects_conversation_locator::ClaudeProjectsConversationLocator;
use crate::infrastructure::services::codex_model_cache::CodexModelCache;
use crate::infrastructure::services::codex_rollout_locator::CodexRolloutLocator;
use crate::infrastructure::services::hook_frame_reader;
use crate::infrastructure::services::hook_socket_listener::{HookSocketListener, ListenerRules};
use crate::infrastructure::services::hook_socket_path;
use crate::infrastructure::services::no_hook_decisions::NoHookDecisions;
use crate::infrastructure::services::path_binary_locator::PathBinaryLocator;
use crate::infrastructure::services::private_hook_settings_file::PrivateHookSettingsFile;
use crate::infrastructure::services::socket_hook_decisions::SocketHookDecisions;

/// How long `<binary> --version` may take before the provider is reported unavailable.
pub const VERSION_TIMEOUT: Duration = Duration::from_secs(3);

/// How long a Codex session's rollout file is waited for after its launch. Codex may only
/// write it once the session is under way, so the wait is generous; it runs on a blocking
/// thread of its own.
pub const SESSION_DISCOVERY_TIMEOUT: Duration = Duration::from_secs(300);

/// The module's use cases, ready to call from entry points.
#[derive(Clone)]
pub struct ProviderHandlers {
    pub list_providers: ListProvidersHandler,
    /// The models to offer when one is chosen (the New session dialog, the assistant's settings).
    pub list_provider_models: ListProviderModelsHandler,
    pub plan_launch: PlanLaunchHandler,
    pub locate_provider_session: LocateProviderSessionHandler,
}

/// Every port and setting of the module: where the provider binaries are found, where provider
/// session ids are discovered, which conversations Claude has, the models the CLIs recorded and the
/// hook new sessions report their activity through
/// (`ProviderHandlers::new` passes the real ones; the tests pass fakes).
pub struct ProviderPorts {
    pub binaries: Arc<dyn BinaryLocator>,
    pub sessions: Arc<dyn ProviderSessionLocator>,
    pub conversations: Arc<dyn ClaudeConversationLocator>,
    pub models: Arc<dyn ModelCatalog>,
    /// `None`: sessions are planned without hooks.
    pub hook: Option<ActivityHook>,
    /// Where Claude's hook settings are written when the hook hands them over in a file.
    pub hook_settings: Arc<dyn HookSettingsFile>,
}

#[cfg(any(test, feature = "test-support"))]
impl ProviderPorts {
    /// Test defaults around `binaries`: no session id is discovered, no
    /// conversation can be looked up (each is resumed), no model recorded, no hook.
    pub fn with_defaults(binaries: Arc<dyn BinaryLocator>) -> Self {
        Self {
            binaries,
            sessions: no_session_locator(),
            conversations: claude_conversation_locator(Arc::new(
                shared::FixedProcessEnvironment::new(Vec::new()),
            )),
            models: no_model_catalog(),
            hook: None,
            hook_settings: private_hook_settings_file(),
        }
    }
}

impl ProviderHandlers {
    /// Production: binaries on the `PATH` of `environment` as it is at each lookup (the user's
    /// login-shell environment, resolved after startup), `--version` bounded by
    /// `VERSION_TIMEOUT`; Claude's conversations looked up in the folder that environment gives
    /// it (`claude_conversation_locator`); Codex's session ids discovered under `codex_home` (see
    /// `codex_home`; `None`: none is), each waited for up to `SESSION_DISCOVERY_TIMEOUT`, and its
    /// models read from the cache it keeps there; sessions planned with `hook` when there is one.
    pub fn new(
        environment: Arc<dyn ProcessEnvironment>,
        codex_home: Option<PathBuf>,
        hook: Option<ActivityHook>,
    ) -> Self {
        Self::build(ProviderPorts {
            binaries: binary_locator(environment.clone(), VERSION_TIMEOUT),
            conversations: claude_conversation_locator(environment),
            sessions: codex_home
                .as_deref()
                .map_or_else(no_session_locator, |home| {
                    codex_session_locator(home.join("sessions"), SESSION_DISCOVERY_TIMEOUT)
                }),
            models: codex_home.map_or_else(no_model_catalog, |home| {
                codex_model_catalog(home.join("models_cache.json"))
            }),
            hook,
            hook_settings: private_hook_settings_file(),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: ProviderPorts) -> Self {
        let ProviderPorts {
            binaries,
            sessions,
            conversations,
            models,
            hook,
            hook_settings,
        } = ports;
        Self {
            list_providers: ListProvidersHandler::new(binaries.clone()),
            list_provider_models: ListProviderModelsHandler::new(models),
            plan_launch: PlanLaunchHandler::new(binaries, conversations, hook, hook_settings),
            locate_provider_session: LocateProviderSessionHandler::new(sessions),
        }
    }
}

/// The `BinaryLocator` over the `PATH` of `environment`, read at each lookup; `--version` runs
/// with that `PATH`, bounded by `version_timeout`.
pub fn binary_locator(
    environment: Arc<dyn ProcessEnvironment>,
    version_timeout: Duration,
) -> Arc<dyn BinaryLocator> {
    Arc::new(PathBinaryLocator::new(environment, version_timeout))
}

/// The `HookSettingsFile` on the local disk, private to the user.
pub fn private_hook_settings_file() -> Arc<dyn HookSettingsFile> {
    Arc::new(PrivateHookSettingsFile::default())
}

/// The `ProviderSessionLocator` of an app that does not know where Codex keeps its rollout
/// files: no session id is ever discovered.
fn no_session_locator() -> Arc<dyn ProviderSessionLocator> {
    Arc::new(CodexRolloutLocator::disabled())
}

/// The `ProviderSessionLocator` reading Codex session ids from the rollout files under
/// `codex_sessions_dir` (tests pass a temporary folder), waiting up to `timeout` each.
pub fn codex_session_locator(
    codex_sessions_dir: PathBuf,
    timeout: Duration,
) -> Arc<dyn ProviderSessionLocator> {
    Arc::new(CodexRolloutLocator::new(codex_sessions_dir, timeout))
}

/// The `ClaudeConversationLocator` on the files Claude keeps under `$CLAUDE_CONFIG_DIR/projects`
/// (`~/.claude/projects` by default), the variables being those of `environment` at each lookup:
/// the ones the session it is asked for is about to start with.
pub fn claude_conversation_locator(
    environment: Arc<dyn ProcessEnvironment>,
) -> Arc<dyn ClaudeConversationLocator> {
    Arc::new(ClaudeProjectsConversationLocator::new(environment))
}

/// The `ModelCatalog` of an app that does not know where Codex keeps its files: no model is.
fn no_model_catalog() -> Arc<dyn ModelCatalog> {
    Arc::new(CodexModelCache::disabled())
}

/// The `ModelCatalog` reading the models Codex recorded in `cache_file` (tests pass a temporary
/// file).
pub fn codex_model_catalog(cache_file: PathBuf) -> Arc<dyn ModelCatalog> {
    Arc::new(CodexModelCache::new(cache_file))
}

/// Where Codex keeps its files (`sessions/`, `models_cache.json`) for a user whose environment is
/// `environment`: `$CODEX_HOME`, else `$HOME/.codex` (on Windows `%USERPROFILE%\.codex` without a
/// `HOME`); `None` without either.
pub fn codex_home(environment: &[(String, String)]) -> Option<PathBuf> {
    let variable = |name: &str| {
        environment
            .iter()
            .rev()
            .find(|(key, value)| shared::is_same_variable(key, name) && !value.is_empty())
            .map(|(_, value)| PathBuf::from(value))
    };
    let home = variable("HOME").or_else(|| {
        if cfg!(windows) {
            variable("USERPROFILE")
        } else {
            None
        }
    });
    variable("CODEX_HOME")
        .or_else(|| home.map(|home| home.join(".codex")))
        .filter(|home| home.is_absolute())
}

#[cfg(any(test, feature = "test-support"))]
pub use crate::infrastructure::services::hook_socket_listener::{
    ListenerRules as HookListenerRules, UserId as HookUserId,
};

/// The listening end of the hook pipeline (a Unix socket `tack-hook` writes to; a named pipe on
/// Windows). Each hook frame is published on the bus it was started with as `ActivityReported`.
/// Stops on `stop` or drop.
pub struct HookListener {
    socket: HookSocketListener,
}

impl HookListener {
    /// Listens on `socket_path`: its directory is created private (0700) if needed, the socket is
    /// 0600, and a stale socket left by a dead app is replaced. On Windows `socket_path` names a
    /// pipe (`\\.\pipe\…`) that only the user's account may open.
    ///
    /// # Errors
    ///
    /// `AddrInUse` when another live app listens there (on Windows: the pipe exists); an I/O
    /// error when the path holds something else or the directory belongs to another user.
    pub fn start(
        socket_path: PathBuf,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<ActivityReported>>,
    ) -> io::Result<Self> {
        HookSocketListener::start(socket_path, clock, events, ListenerRules::default())
            .map(|socket| Self { socket })
    }

    /// `start` with other rules than the app's.
    ///
    /// # Errors
    ///
    /// As `start`.
    #[cfg(any(test, feature = "test-support"))]
    pub fn start_with_rules(
        socket_path: PathBuf,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<ActivityReported>>,
        rules: HookListenerRules,
    ) -> io::Result<Self> {
        HookSocketListener::start(socket_path, clock, events, rules).map(|socket| Self { socket })
    }

    pub fn socket_path(&self) -> &Path {
        self.socket.path()
    }

    /// Answers the hooks that wait on this listener for the app's decision (a Claude
    /// `PermissionRequest` whose `awaiting` is set).
    pub fn decisions(&self) -> Arc<dyn HookDecisions> {
        Arc::new(SocketHookDecisions::new(self.socket.waiting()))
    }

    /// Ends the listener and removes its socket. Idempotent.
    pub fn stop(&self) {
        self.socket.stop();
    }
}

/// Largest frame the hook listener accepts. `tack-hook` has its own copy (it depends on no
/// crate of the app); its tests check the two are equal.
pub const HOOK_MAX_FRAME_BYTES: usize = hook_frame_reader::MAX_FRAME_BYTES;

/// The version of the hook wire protocol (the hook's envelope and the app's reply), checked by
/// `tack-hook`'s tests like `HOOK_MAX_FRAME_BYTES`.
pub const HOOK_PROTOCOL_VERSION: u64 = hook_envelope_mapper::VERSION;

const _: () = assert!(hook_envelope_mapper::VERSION == hook_reply_mapper::VERSION);

/// The app's hook socket: `$XDG_RUNTIME_DIR/tack-ide/hooks.sock`, or
/// `/tmp/tack-ide-<uid>/hooks.sock` without a usable `XDG_RUNTIME_DIR`.
#[cfg(unix)]
pub fn default_hook_socket_path() -> PathBuf {
    hook_socket_path(std::env::var_os("XDG_RUNTIME_DIR").as_deref())
}

/// The app's hook pipe: `\\.\pipe\tack-ide-hooks-<random>`, another each call (each start of
/// the app), so no other process can claim it first. `tack-hook` learns it from the session's
/// environment (`TACK_HOOK_SOCKET`).
#[cfg(windows)]
pub fn default_hook_socket_path() -> PathBuf {
    hook_socket_path::fresh_pipe()
}

/// `default_hook_socket_path` for a given `XDG_RUNTIME_DIR` value.
#[cfg(unix)]
pub fn hook_socket_path(xdg_runtime_dir: Option<&OsStr>) -> PathBuf {
    hook_socket_path::resolve(xdg_runtime_dir)
}

/// `HookDecisions` for an app without a hook listener: no hook waits, every answer is
/// `HookDecisionError::Gone`.
pub fn no_hook_decisions() -> Arc<dyn HookDecisions> {
    Arc::new(NoHookDecisions)
}

/// The `ActivitySource` consumers subscribe to: the activity published on `events`.
pub fn activity_source(events: Arc<dyn EventBus<ActivityReported>>) -> Arc<dyn ActivitySource> {
    Arc::new(BusActivitySource::new(events))
}
