//! Builds the Project module: the project store (SQLite), the filesystem inspector, the git
//! port (the Changes module's, through its contract), the worktree watcher and every handler.
//! The module publishes `ProjectOpened` / `ProjectClosed` on buses of its own (other modules
//! subscribe to `opened()`, `closed()` and `trust_changed()`; they ask which folders are trusted
//! through `trusted_roots()`). The composition root manages `ProjectHandlers` as Tauri state;
//! once the app is set up it calls `start_worktree_watching`, registers `ui_events()` and calls
//! `forward_events_to_ui`.
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), projects can
//! also be kept in memory (`ProjectStore::in_memory`) and new projects' defaults faked
//! (`ProjectHandlers::with_new_project_defaults`).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use shared::{BroadcastEventBus, Clock, DebounceWindows, EventBus, SharedError, TrustedRoots};
use storage::SqlitePool;
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::unwatch_all_worktrees_command::UnwatchAllWorktreesCommand;
use crate::application::handlers::close_project_handler::CloseProjectHandler;
use crate::application::handlers::create_project_worktree_handler::CreateProjectWorktreeHandler;
use crate::application::handlers::find_containing_worktree_handler::FindContainingWorktreeHandler;
use crate::application::handlers::get_folder_trust_handler::GetFolderTrustHandler;
use crate::application::handlers::known_project_worktrees_handler::KnownProjectWorktreesHandler;
use crate::application::handlers::list_open_projects_handler::ListOpenProjectsHandler;
use crate::application::handlers::list_project_worktrees_handler::ListProjectWorktreesHandler;
use crate::application::handlers::list_recent_projects_handler::ListRecentProjectsHandler;
use crate::application::handlers::open_project_handler::OpenProjectHandler;
use crate::application::handlers::set_project_trust_handler::SetProjectTrustHandler;
use crate::application::handlers::sync_worktree_watches_handler::SyncWorktreeWatchesHandler;
use crate::application::handlers::unwatch_all_worktrees_handler::UnwatchAllWorktreesHandler;
use crate::application::handlers::update_project_settings_handler::UpdateProjectSettingsHandler;
use crate::application::ports::directory_inspector::DirectoryInspector;
use crate::application::ports::new_project_defaults::NewProjectDefaults;
use crate::application::ports::project_git::ProjectGit;
use crate::application::ports::worktree_watcher::WorktreeWatcher;
use crate::application::services::folder_trust_rules::FolderTrustRules;
use crate::application::services::worktree_catalog::WorktreeCatalog;
use crate::application::services::worktree_watching::WorktreeWatching;
use crate::domain::events::project_closed::ProjectClosed;
use crate::domain::events::project_opened::ProjectOpened;
use crate::domain::events::project_trust_changed::ProjectTrustChanged;
use crate::domain::events::project_worktrees_changed::ProjectWorktreesChanged;
use crate::domain::repositories::project_repository::ProjectRepository;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::repositories::in_memory_project_repository::InMemoryProjectRepository;
use crate::infrastructure::repositories::in_memory_project_worktrees_repository::InMemoryProjectWorktreesRepository;
use crate::infrastructure::repositories::sqlite_project_repository::SqliteProjectRepository;
use crate::infrastructure::services::fs_directory_inspector::FsDirectoryInspector;
use crate::infrastructure::services::module_new_project_defaults::ModuleNewProjectDefaults;
use crate::infrastructure::services::module_project_git::ModuleProjectGit;
use crate::infrastructure::services::notify_worktree_watcher::NotifyWorktreeWatcher;
use crate::presentation::event_handlers::on_project_closed;
use crate::presentation::event_handlers::on_project_opened;
use crate::presentation::gateways::project_trust_changed_event::ProjectTrustChangedEvent;
use crate::presentation::gateways::project_trust_changed_gateway;
use crate::presentation::gateways::project_worktrees_changed_event::ProjectWorktreesChangedEvent;
use crate::presentation::gateways::project_worktrees_changed_gateway;

/// How long listing a repository's worktrees (or locating it) may take.
pub const GIT_TIMEOUT: Duration = Duration::from_secs(5);
/// How long `git worktree add` (a checkout) may take.
pub const WORKTREE_ADD_TIMEOUT: Duration = Duration::from_secs(120);
/// How the worktree watcher groups a project's registry changes: `git worktree add` writes
/// several files in a few ms; the sidebar's budget is 2 s.
pub const WORKTREE_WATCH_DEBOUNCE: DebounceWindows =
    DebounceWindows::new(Duration::from_millis(150), Duration::from_millis(600));

/// The module's use cases, ready to call from entry points (Tauri commands, other modules'
/// adapters through this contract). Clones share the same projects.
#[derive(Clone)]
pub struct ProjectHandlers {
    pub open_project: OpenProjectHandler,
    pub close_project: CloseProjectHandler,
    pub list_open_projects: ListOpenProjectsHandler,
    pub list_recent_projects: ListRecentProjectsHandler,
    pub update_project_settings: UpdateProjectSettingsHandler,
    /// The user trusts a project, or takes the trust back.
    pub set_project_trust: SetProjectTrustHandler,
    /// Whether a folder is trusted and which project decides it.
    pub get_folder_trust: GetFolderTrustHandler,
    pub list_project_worktrees: ListProjectWorktreesHandler,
    /// The last listing of a project's worktrees (other modules attribute tool calls with it).
    pub known_project_worktrees: KnownProjectWorktreesHandler,
    /// Which worktree of a project a path is in (other modules attribute tool calls with it).
    pub find_containing_worktree: FindContainingWorktreeHandler,
    pub create_project_worktree: CreateProjectWorktreeHandler,
    pub sync_worktree_watches: SyncWorktreeWatchesHandler,
    /// Stops every worktree watch (the app is quitting).
    pub unwatch_all_worktrees: UnwatchAllWorktreesHandler,
    opened: Arc<dyn EventBus<ProjectOpened>>,
    closed: Arc<dyn EventBus<ProjectClosed>>,
    worktrees_changed: Arc<dyn EventBus<ProjectWorktreesChanged>>,
    trust_changed: Arc<dyn EventBus<ProjectTrustChanged>>,
    trust: FolderTrustRules,
}

/// Where projects are kept.
pub struct ProjectStore(Arc<dyn ProjectRepository>);

impl ProjectStore {
    /// Saved in `pool` (`projects`), across restarts: every project is loaded now (blocking);
    /// saves fail with `StorageReadOnly` when the database only accepts reads.
    pub fn sqlite(pool: SqlitePool) -> Self {
        Self(Arc::new(SqliteProjectRepository::load(pool)))
    }

    /// In memory only (the application tests).
    #[cfg(any(test, feature = "test-support"))]
    pub fn in_memory() -> Self {
        Self(Arc::new(InMemoryProjectRepository::default()))
    }
}

/// Every port of the module: where projects are kept, what checks folders, git, what follows
/// the worktree registries, the clock and where `ProjectOpened` / `ProjectClosed` are published
/// (`ProjectHandlers::new` passes the real ones and the module's own buses; the tests pass
/// fakes).
pub struct ProjectPorts {
    pub projects: ProjectStore,
    pub inspector: Arc<dyn DirectoryInspector>,
    pub git: Arc<dyn ProjectGit>,
    pub watcher: Arc<dyn WorktreeWatcher>,
    pub clock: Arc<dyn Clock>,
    pub opened: Arc<dyn EventBus<ProjectOpened>>,
    pub closed: Arc<dyn EventBus<ProjectClosed>>,
}

impl ProjectHandlers {
    /// Production: projects are saved in `pool` (every project is loaded now, blocking; saves
    /// fail with `StorageReadOnly` when the database only accepts reads), folders are checked
    /// on the local filesystem, worktrees are listed and created with `git` from `PATH` and
    /// followed with `notify`. `ProjectOpened` and `ProjectClosed` are published on buses of the
    /// module's own.
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> Self {
        Self::build(ProjectPorts {
            projects: ProjectStore::sqlite(pool),
            inspector: Arc::new(FsDirectoryInspector),
            git: production_git(),
            watcher: Arc::new(NotifyWorktreeWatcher::new(WORKTREE_WATCH_DEBOUNCE)),
            clock,
            opened: Arc::new(BroadcastEventBus::<ProjectOpened>::default()),
            closed: Arc::new(BroadcastEventBus::<ProjectClosed>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: ProjectPorts) -> Self {
        let ProjectPorts {
            projects,
            inspector,
            git,
            watcher,
            clock,
            opened,
            closed,
        } = ports;
        let repository = projects.0;
        let changes = Arc::new(Mutex::new(()));
        let watching = WorktreeWatching::default();
        let worktrees_changed: Arc<dyn EventBus<ProjectWorktreesChanged>> =
            Arc::new(BroadcastEventBus::<ProjectWorktreesChanged>::default());
        let trust_changed: Arc<dyn EventBus<ProjectTrustChanged>> =
            Arc::new(BroadcastEventBus::<ProjectTrustChanged>::default());
        let catalog = WorktreeCatalog::new(
            repository.clone(),
            git.clone(),
            Arc::new(InMemoryProjectWorktreesRepository::default()),
            worktrees_changed.clone(),
            clock.clone(),
        );
        let trust = FolderTrustRules::new(repository.clone(), catalog.clone(), inspector.clone());
        Self {
            open_project: OpenProjectHandler::new(
                repository.clone(),
                inspector.clone(),
                clock,
                opened.clone(),
                changes.clone(),
            ),
            close_project: CloseProjectHandler::new(
                repository.clone(),
                closed.clone(),
                changes.clone(),
            ),
            list_open_projects: ListOpenProjectsHandler::new(repository.clone()),
            list_recent_projects: ListRecentProjectsHandler::new(repository.clone()),
            update_project_settings: UpdateProjectSettingsHandler::new(
                repository.clone(),
                catalog.clone(),
                changes.clone(),
            ),
            set_project_trust: SetProjectTrustHandler::new(
                repository.clone(),
                trust_changed.clone(),
                changes,
            ),
            get_folder_trust: GetFolderTrustHandler::new(trust.clone()),
            list_project_worktrees: ListProjectWorktreesHandler::new(catalog.clone()),
            known_project_worktrees: KnownProjectWorktreesHandler::new(catalog.clone()),
            find_containing_worktree: FindContainingWorktreeHandler::new(catalog.clone()),
            create_project_worktree: CreateProjectWorktreeHandler::new(
                catalog.clone(),
                git,
                inspector,
            ),
            sync_worktree_watches: SyncWorktreeWatchesHandler::new(
                repository,
                catalog,
                watcher.clone(),
                watching.clone(),
            ),
            unwatch_all_worktrees: UnwatchAllWorktreesHandler::new(watcher, watching),
            opened,
            closed,
            worktrees_changed,
            trust_changed,
            trust,
        }
    }

    /// New projects take their worktree mode from Settings (read on each first open).
    #[must_use]
    pub fn reading_defaults_from(self, settings: &settings::wiring::SettingsHandlers) -> Self {
        self.taking_defaults_from(Arc::new(ModuleNewProjectDefaults::new(settings.clone())))
    }

    /// New projects get what `defaults` says (tests use a fake).
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn with_new_project_defaults(self, defaults: Arc<dyn NewProjectDefaults>) -> Self {
        self.taking_defaults_from(defaults)
    }

    fn taking_defaults_from(mut self, defaults: Arc<dyn NewProjectDefaults>) -> Self {
        self.open_project = self.open_project.with_defaults(defaults);
        self
    }

    /// Where `ProjectOpened` is published (subscribe to follow the projects that open).
    pub fn opened(&self) -> &dyn EventBus<ProjectOpened> {
        self.opened.as_ref()
    }

    /// Where `ProjectClosed` is published (subscribe to follow the projects that close).
    pub fn closed(&self) -> &dyn EventBus<ProjectClosed> {
        self.closed.as_ref()
    }

    /// Where `ProjectWorktreesChanged` is published (subscribe to follow a project's
    /// worktrees).
    pub fn worktrees_changed(&self) -> &dyn EventBus<ProjectWorktreesChanged> {
        self.worktrees_changed.as_ref()
    }

    /// Where `ProjectTrustChanged` is published (subscribe to follow what the user trusts).
    pub fn trust_changed(&self) -> &dyn EventBus<ProjectTrustChanged> {
        self.trust_changed.as_ref()
    }

    /// The folders the user trusts: the trusted projects' and their worktrees'. Read on every
    /// call; may block.
    pub fn trusted_roots(&self) -> Arc<dyn TrustedRoots> {
        Arc::new(self.trust.clone())
    }

    /// Watches the worktrees of the open projects from now on (and of each project opened later; a
    /// closed one stops being watched). Call once, after the app is set up.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime.
    pub fn start_worktree_watching(&self) -> Result<(), SharedError> {
        on_project_opened::start(self.opened.subscribe(), self.sync_worktree_watches.clone())?;
        on_project_closed::start(self.closed.subscribe(), self.sync_worktree_watches.clone())?;
        Ok(())
    }

    /// The app's exit: the open projects' worktrees stop being watched, for good (a late sync
    /// watches nothing).
    pub fn shutdown(&self) {
        let worktrees = self
            .unwatch_all_worktrees
            .handle(UnwatchAllWorktreesCommand {});
        tracing::info!(worktrees, "worktree watchers stopped");
    }
}

/// `git` from `PATH`, through the Changes module's git port.
fn production_git() -> Arc<dyn ProjectGit> {
    Arc::new(ModuleProjectGit::new(
        ::changes::wiring::restricted_cli_git(GIT_TIMEOUT),
        ::changes::wiring::restricted_cli_git(WORKTREE_ADD_TIMEOUT),
    ))
}

/// The app's inspector and git, for tests that wrap the first or use both with other ports.
#[cfg(any(test, feature = "test-support"))]
pub fn real_inspector_and_git() -> (Arc<dyn DirectoryInspector>, Arc<dyn ProjectGit>) {
    (Arc::new(FsDirectoryInspector), production_git())
}

/// The worktree watcher (`notify`) with its bursts grouped by `windows` instead of
/// `WORKTREE_WATCH_DEBOUNCE` (tests pass short ones).
#[cfg(any(test, feature = "test-support"))]
pub fn debounced_worktree_watcher(windows: DebounceWindows) -> Arc<dyn WorktreeWatcher> {
    Arc::new(NotifyWorktreeWatcher::new(windows))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![ProjectWorktreesChangedEvent, ProjectTrustChangedEvent]
}

/// Forwards `ProjectWorktreesChanged` (`project-worktrees-changed`) and `ProjectTrustChanged`
/// (`project-trust-changed`) to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &ProjectHandlers,
) -> Result<(), SharedError> {
    project_worktrees_changed_gateway::start(app.clone(), handlers.worktrees_changed.subscribe())?;
    project_trust_changed_gateway::start(app.clone(), handlers.trust_changed.subscribe())?;
    Ok(())
}
