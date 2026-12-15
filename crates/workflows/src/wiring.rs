//! Builds the Workflows module: the profile source, the artifact files, git inspector and
//! watcher adapters (over the Files and Changes modules' contracts), the app-stored workflows
//! (SQLite) and the open projects (the Project module's contract), the module's bus and every
//! handler. The composition root manages `WorkflowHandlers` as Tauri state, registers
//! `ui_events()` and calls `forward_events_to_ui` once the app is set up.

#[cfg(any(test, feature = "test-support"))]
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use changes::Git;
use files::EntryWatcher;
use projects::wiring::ProjectHandlers;
#[cfg(any(test, feature = "test-support"))]
use shared::TrustedRoots;
use shared::{BroadcastEventBus, EventBus, KnownRoots, RootAllowList, SharedError};
use storage::SqlitePool;
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::commands::unwatch_all_artifacts_command::UnwatchAllArtifactsCommand;
use crate::application::handlers::create_workflow_profile_handler::CreateWorkflowProfileHandler;
use crate::application::handlers::export_workflow_to_repo_handler::ExportWorkflowToRepoHandler;
use crate::application::handlers::get_workflow_setup_handler::GetWorkflowSetupHandler;
use crate::application::handlers::list_artifacts_handler::ListArtifactsHandler;
use crate::application::handlers::list_plans_across_worktrees_handler::ListPlansAcrossWorktreesHandler;
use crate::application::handlers::list_workflow_features_handler::ListWorkflowFeaturesHandler;
use crate::application::handlers::preview_workflow_handler::PreviewWorkflowHandler;
use crate::application::handlers::read_artifact_document_handler::ReadArtifactDocumentHandler;
use crate::application::handlers::read_plan_progress_handler::ReadPlanProgressHandler;
use crate::application::handlers::read_task_lists_handler::ReadTaskListsHandler;
use crate::application::handlers::resolve_session_workflow_handler::ResolveSessionWorkflowHandler;
use crate::application::handlers::save_workflow_profile_handler::SaveWorkflowProfileHandler;
use crate::application::handlers::set_workflow_off_handler::SetWorkflowOffHandler;
use crate::application::handlers::unwatch_all_artifacts_handler::UnwatchAllArtifactsHandler;
use crate::application::handlers::unwatch_artifacts_handler::UnwatchArtifactsHandler;
use crate::application::handlers::watch_artifacts_handler::WatchArtifactsHandler;
use crate::application::ports::artifact_files::ArtifactFiles;
use crate::application::ports::artifact_watcher::ArtifactWatcher;
use crate::application::ports::workflow_profile_source::WorkflowProfileSource;
use crate::application::ports::workflow_projects::WorkflowProjects;
use crate::application::ports::worktree_inspector::WorktreeInspector;
use crate::application::services::artifact_change_publisher::ArtifactChangePublisher;
use crate::application::services::artifact_lister::ArtifactLister;
use crate::application::services::effective_profile::EffectiveProfile;
use crate::application::services::feature_resolver::FeatureResolver;
use crate::application::services::ticket_resolver::TicketResolver;
use crate::application::services::workflow_resolver::WorkflowResolver;
use crate::application::services::workflow_setup_reader::WorkflowSetupReader;
use crate::application::services::workflow_setup_writer::WorkflowSetupWriter;
use crate::application::services::working_trees::WorkingTrees;
use crate::domain::events::artifacts_changed::ArtifactsChanged;
use crate::domain::repositories::project_workflow_repository::ProjectWorkflowRepository;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::repositories::in_memory_project_workflow_repository::InMemoryProjectWorkflowRepository;
use crate::infrastructure::repositories::sqlite_project_workflow_repository::SqliteProjectWorkflowRepository;
use crate::infrastructure::services::fs_workflow_profile_source::FsWorkflowProfileSource;
use crate::infrastructure::services::module_artifact_files::ModuleArtifactFiles;
use crate::infrastructure::services::module_artifact_watcher::ModuleArtifactWatcher;
use crate::infrastructure::services::module_workflow_projects::ModuleWorkflowProjects;
use crate::infrastructure::services::module_worktree_inspector::ModuleWorktreeInspector;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::no_workflow_projects::NoWorkflowProjects;
use crate::presentation::gateways::artifacts_changed_event::ArtifactsChangedEvent;
use crate::presentation::gateways::artifacts_changed_gateway;

/// How long a `git` call may take before it is killed and the branch is treated as unknown.
pub const GIT_TIMEOUT: Duration = Duration::from_secs(3);

/// The module's use cases, ready to call from entry points (Tauri commands).
pub struct WorkflowHandlers {
    pub resolve_session_workflow: ResolveSessionWorkflowHandler,
    pub list_artifacts: ListArtifactsHandler,
    pub read_plan_progress: ReadPlanProgressHandler,
    pub read_task_lists: ReadTaskListsHandler,
    pub read_artifact_document: ReadArtifactDocumentHandler,
    pub list_plans_across_worktrees: ListPlansAcrossWorktreesHandler,
    pub watch_artifacts: WatchArtifactsHandler,
    pub unwatch_artifacts: UnwatchArtifactsHandler,
    /// The app's exit stops every watcher.
    pub unwatch_all_artifacts: UnwatchAllArtifactsHandler,
    pub create_workflow_profile: CreateWorkflowProfileHandler,
    pub get_workflow_setup: GetWorkflowSetupHandler,
    pub save_workflow_profile: SaveWorkflowProfileHandler,
    pub set_workflow_off: SetWorkflowOffHandler,
    pub export_workflow_to_repo: ExportWorkflowToRepoHandler,
    pub preview_workflow: PreviewWorkflowHandler,
    pub list_workflow_features: ListWorkflowFeaturesHandler,
    roots: RootAllowList,
    changes: Arc<dyn EventBus<ArtifactsChanged>>,
}

/// Every dependency of the module: its ports and its bus (`WorkflowHandlers::new` passes the
/// real ones and the module's own bus; the application tests pass fakes).
pub struct WorkflowPorts {
    pub source: Arc<dyn WorkflowProfileSource>,
    pub files: Arc<dyn ArtifactFiles>,
    pub inspector: Arc<dyn WorktreeInspector>,
    pub watcher: Arc<dyn ArtifactWatcher>,
    pub changes: Arc<dyn EventBus<ArtifactsChanged>>,
    /// The workflows set per project in the app.
    pub store: Arc<dyn ProjectWorkflowRepository>,
    /// The open projects (and their worktrees): a working tree's app-stored workflow is its
    /// project's.
    pub projects: Arc<dyn WorkflowProjects>,
}

impl WorkflowHandlers {
    /// Production: files read through the Files module and followed through its shared
    /// `entries` watcher (`files::wiring::entry_watcher`), `git` from `PATH` through the Changes
    /// module, the workflows set per project kept in the app's database (`pool`,
    /// `workflow_profiles`) and the open projects from the Project module (`projects`). Changes
    /// are published on a bus of the module's own (`changes()`). Blocking (asks the database
    /// whether it accepts writes).
    pub fn new(
        pool: SqlitePool,
        projects: ProjectHandlers,
        entries: Arc<dyn EntryWatcher>,
    ) -> Self {
        let trusted = projects.trusted_roots();
        Self::build(real_ports(
            entries,
            ::changes::wiring::cli_git(GIT_TIMEOUT, trusted),
            Arc::new(SqliteProjectWorkflowRepository::new(pool)),
            Arc::new(ModuleWorkflowProjects::new(projects)),
        ))
    }

    /// The real adapters with a given `git` binary and timeout (tests use a fake, hanging git)
    /// and the folders `trusted`; app-stored workflows in memory, no project known.
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_git(
        entries: Arc<dyn EntryWatcher>,
        git: impl Into<PathBuf>,
        timeout: Duration,
        trusted: Arc<dyn TrustedRoots>,
    ) -> Self {
        Self::build(real_ports(
            entries,
            ::changes::wiring::cli_git_at(git.into(), timeout, trusted),
            in_memory_workflow_store(),
            Arc::new(NoWorkflowProjects),
        ))
    }

    /// Every handler, each built once, over `ports`.
    pub fn build(ports: WorkflowPorts) -> Self {
        let roots = RootAllowList::default();
        let effective = Arc::new(EffectiveProfile::new(
            ports.source.clone(),
            ports.files.clone(),
            ports.store.clone(),
            ports.projects.clone(),
            roots.clone(),
        ));
        let tickets = Arc::new(TicketResolver::new(
            ports.files.clone(),
            ports.inspector.clone(),
        ));
        let features = Arc::new(FeatureResolver::new(ports.files.clone()));
        let trees = Arc::new(WorkingTrees::new(ports.inspector.clone()));
        let resolver = Arc::new(WorkflowResolver::new(
            effective.clone(),
            tickets.clone(),
            features.clone(),
            trees.clone(),
        ));
        let lister = Arc::new(ArtifactLister::new(ports.files.clone()));
        let publisher = Arc::new(ArtifactChangePublisher::new(ports.changes.clone()));
        let setup = Arc::new(WorkflowSetupReader::new(effective.clone()));
        let writer = Arc::new(WorkflowSetupWriter::new(
            effective.clone(),
            trees.clone(),
            ports.store.clone(),
            publisher.clone(),
            setup.clone(),
        ));
        Self {
            resolve_session_workflow: ResolveSessionWorkflowHandler::new(resolver.clone(), tickets),
            list_artifacts: ListArtifactsHandler::new(resolver.clone(), lister.clone()),
            read_plan_progress: ReadPlanProgressHandler::new(resolver.clone(), lister.clone()),
            read_task_lists: ReadTaskListsHandler::new(resolver.clone(), ports.files.clone()),
            read_artifact_document: ReadArtifactDocumentHandler::new(
                ports.files.clone(),
                roots.clone(),
            ),
            list_plans_across_worktrees: ListPlansAcrossWorktreesHandler::new(
                effective.clone(),
                trees.clone(),
                ports.files.clone(),
            ),
            watch_artifacts: WatchArtifactsHandler::new(
                effective.clone(),
                resolver.clone(),
                ports.watcher.clone(),
                publisher.clone(),
            ),
            unwatch_artifacts: UnwatchArtifactsHandler::new(ports.watcher.clone()),
            unwatch_all_artifacts: UnwatchAllArtifactsHandler::new(ports.watcher.clone()),
            create_workflow_profile: CreateWorkflowProfileHandler::new(
                ports.source.clone(),
                roots.clone(),
            ),
            get_workflow_setup: GetWorkflowSetupHandler::new(setup.clone()),
            save_workflow_profile: SaveWorkflowProfileHandler::new(writer.clone()),
            set_workflow_off: SetWorkflowOffHandler::new(writer),
            export_workflow_to_repo: ExportWorkflowToRepoHandler::new(
                effective.clone(),
                trees.clone(),
                publisher,
                setup,
            ),
            preview_workflow: PreviewWorkflowHandler::new(effective.clone(), resolver, lister),
            list_workflow_features: ListWorkflowFeaturesHandler::new(effective, features, trees),
            roots,
            changes: ports.changes,
        }
    }

    /// Where `ArtifactsChanged` is published (subscribe to follow the watched artifacts).
    pub fn changes(&self) -> &dyn EventBus<ArtifactsChanged> {
        self.changes.as_ref()
    }

    /// From now on only `known` roots are served (open projects' and live sessions' folders);
    /// until then any absolute folder is. Releasing a watcher works for any root.
    pub fn restrict_roots_to(&self, known: Arc<dyn KnownRoots>) {
        self.roots.restrict_to(known);
    }

    /// A (re)loaded page starts with no watched artifacts: the trees the previous page showed
    /// are no longer watched.
    pub fn release_page(&self) {
        self.unwatch_all_artifacts
            .handle(UnwatchAllArtifactsCommand);
    }

    /// The app's exit: no artifact tree stays watched.
    pub fn shutdown(&self) {
        self.release_page();
    }
}

/// The real profile source, files, git inspector and watcher, with `store`, `projects` and a
/// bus of the module's own.
fn real_ports(
    entries: Arc<dyn EntryWatcher>,
    git: Arc<dyn Git>,
    store: Arc<dyn ProjectWorkflowRepository>,
    projects: Arc<dyn WorkflowProjects>,
) -> WorkflowPorts {
    let files = ::files::wiring::file_system();
    WorkflowPorts {
        source: Arc::new(FsWorkflowProfileSource::new(files.clone())),
        files: Arc::new(ModuleArtifactFiles::new(files)),
        inspector: Arc::new(ModuleWorktreeInspector::new(git)),
        watcher: Arc::new(ModuleArtifactWatcher::new(entries)),
        changes: Arc::new(BroadcastEventBus::<ArtifactsChanged>::default()),
        store,
        projects,
    }
}

/// The workflows set per project kept in memory (the tests).
#[cfg(any(test, feature = "test-support"))]
pub fn in_memory_workflow_store() -> Arc<dyn ProjectWorkflowRepository> {
    Arc::new(InMemoryProjectWorkflowRepository::default())
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![ArtifactsChangedEvent]
}

/// Forwards `ArtifactsChanged` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &WorkflowHandlers,
) -> Result<(), SharedError> {
    artifacts_changed_gateway::start(app.clone(), handlers.changes.subscribe())?;
    Ok(())
}
