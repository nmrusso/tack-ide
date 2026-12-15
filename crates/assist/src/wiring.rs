//! Builds the Assist module: the engines over the user's `claude` and `codex` (found on the
//! login-shell `PATH`), the project's files through the Files module's `FileSystem`, Settings →
//! Assistant through the Settings module, and every handler. The composition root manages
//! `AssistHandlers` as Tauri state, registers `ui_events()`, restricts the roots
//! (`restrict_roots_to`) and calls `forward_events_to_ui` once the app is set up; a (re)loaded
//! page (`release_page`) and the app's exit (`shutdown`) cancel every running request.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use settings::wiring::SettingsHandlers;
use shared::{
    BroadcastEventBus, EventBus, KnownRoots, ProcessEnvironment, RootAllowList, SharedError,
    TrustedRoots,
};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::cancel_all_assists_command::CancelAllAssistsCommand;
use crate::application::handlers::cancel_all_assists_handler::CancelAllAssistsHandler;
use crate::application::handlers::cancel_assist_handler::CancelAssistHandler;
use crate::application::handlers::start_assist_handler::StartAssistHandler;
use crate::application::ports::assist_engine::AssistEngine;
use crate::application::ports::assistant_preferences::AssistantPreferences;
use crate::application::ports::project_files::ProjectFiles;
use crate::application::services::assist_engines::AssistEngines;
use crate::application::services::assist_runs::AssistRuns;
use crate::domain::events::assist_progressed::AssistProgressed;
use crate::infrastructure::services::claude_headless::ClaudeHeadless;
use crate::infrastructure::services::codex_exec::CodexExec;
use crate::infrastructure::services::module_assistant_preferences::ModuleAssistantPreferences;
use crate::infrastructure::services::module_project_files::ModuleProjectFiles;
use crate::presentation::gateways::assist_progress_event::AssistProgressEvent;
use crate::presentation::gateways::assist_progress_gateway;

/// Progress events buffered per subscriber: text streams in many small pieces.
const PROGRESS_CAPACITY: usize = 4_096;

/// How long the app's exit waits for the cancelled requests' CLIs to end (`shutdown`).
pub const EXIT_GRACE: Duration = Duration::from_secs(2);

/// The module's use cases, ready to call from entry points (Tauri commands, the app's exit).
#[derive(Clone)]
pub struct AssistHandlers {
    pub start_assist: StartAssistHandler,
    pub cancel_assist: CancelAssistHandler,
    /// The app's exit stops every running request.
    pub cancel_all_assists: CancelAllAssistsHandler,
    progress: Arc<dyn EventBus<AssistProgressed>>,
    roots: RootAllowList,
}

/// Every port of the module: the engines over each CLI, the project's files, Settings →
/// Assistant and the folders the user trusts (`AssistHandlers::new` passes the real ones; the tests pass fakes).
pub struct AssistPorts {
    pub claude: Arc<dyn AssistEngine>,
    pub codex: Arc<dyn AssistEngine>,
    pub files: Arc<dyn ProjectFiles>,
    pub preferences: Arc<dyn AssistantPreferences>,
    pub trusted_roots: Arc<dyn TrustedRoots>,
}

impl AssistHandlers {
    /// Production: `claude` and `codex` looked up on the `PATH` of `environment` (the user's
    /// login environment, which the CLIs also run with), files read from the local disk, and
    /// Settings → Assistant read from `settings` on every request. The project's own context
    /// (instructions, skills, hooks) loads only in `trusted_roots`.
    pub fn new(
        environment: Arc<dyn ProcessEnvironment>,
        settings: &SettingsHandlers,
        trusted_roots: Arc<dyn TrustedRoots>,
    ) -> Self {
        Self::build(AssistPorts {
            claude: claude_headless(PathBuf::from("claude"), environment.clone()),
            codex: codex_exec(PathBuf::from("codex"), environment),
            files: project_files(),
            preferences: Arc::new(ModuleAssistantPreferences::new(settings.clone())),
            trusted_roots,
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: AssistPorts) -> Self {
        let progress: Arc<dyn EventBus<AssistProgressed>> =
            Arc::new(BroadcastEventBus::<AssistProgressed>::new(
                PROGRESS_CAPACITY,
            ));
        let roots = RootAllowList::default();
        let runs = AssistRuns::new(progress.clone());
        Self {
            start_assist: StartAssistHandler::new(
                roots.clone(),
                ports.trusted_roots,
                ports.files,
                ports.preferences,
                AssistEngines::new(ports.claude, ports.codex),
                runs.clone(),
            ),
            cancel_assist: CancelAssistHandler::new(runs.clone()),
            cancel_all_assists: CancelAllAssistsHandler::new(runs),
            progress,
            roots,
        }
    }

    /// From now on only `known` roots are served (open projects' and live sessions' folders);
    /// until then any absolute folder is.
    pub fn restrict_roots_to(&self, known: Arc<dyn KnownRoots>) {
        self.roots.restrict_to(known);
    }

    /// Where `AssistProgressed` is published (subscribe to follow the requests).
    pub fn progress(&self) -> &dyn EventBus<AssistProgressed> {
        self.progress.as_ref()
    }

    /// A (re)loaded page waits for no answer: the running requests are cancelled (their CLIs'
    /// process groups killed), not waited for.
    pub fn release_page(&self) {
        self.cancel_all(Duration::ZERO);
    }

    /// The app's exit: the running requests are cancelled, waiting up to `EXIT_GRACE` for their
    /// CLIs to end.
    pub fn shutdown(&self) {
        self.cancel_all(EXIT_GRACE);
    }

    fn cancel_all(&self, wait_for_end: Duration) {
        let cancelled = self
            .cancel_all_assists
            .handle(CancelAllAssistsCommand { wait_for_end });
        if cancelled > 0 {
            tracing::info!(cancelled, "assist requests cancelled");
        }
    }
}

/// The `AssistEngine` over Claude Code at `program` (a bare name is looked up on the `PATH` of
/// `environment` at each run; tests pass a fake script's path).
pub fn claude_headless(
    program: PathBuf,
    environment: Arc<dyn ProcessEnvironment>,
) -> Arc<dyn AssistEngine> {
    Arc::new(ClaudeHeadless::new(program, environment))
}

/// The `AssistEngine` over Codex at `program` (like `claude_headless`).
pub fn codex_exec(
    program: PathBuf,
    environment: Arc<dyn ProcessEnvironment>,
) -> Arc<dyn AssistEngine> {
    Arc::new(CodexExec::new(program, environment))
}

/// The `ProjectFiles` over the Files module's `FileSystem` on the local disk.
pub fn project_files() -> Arc<dyn ProjectFiles> {
    Arc::new(ModuleProjectFiles::new(files::wiring::file_system()))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![AssistProgressEvent]
}

/// Forwards `AssistProgressed` to the UI (`assist-progress`). Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &AssistHandlers,
) -> Result<(), SharedError> {
    assist_progress_gateway::start(app.clone(), handlers.progress.subscribe())
}
