//! Builds the Runs module: the run configuration repository (SQLite in the app, in memory for
//! the application tests), the adapters onto the Terminal, Session and Agents modules, the port
//! probe, the files of previews, the module's buses and every handler. The composition root
//! hands over how to build the preview host (the desktop app's child webviews, reporting on the
//! module's bus), manages `RunHandlers` as Tauri state, registers `preview_plugin()` and
//! `ui_events()`, then (once the app is set up) calls `start_event_handlers` with the Terminal
//! module's exits and `forward_events_to_ui`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use agents::wiring::AgentHandlers;
use sessions::wiring::SessionHandlers;
use shared::{BroadcastEventBus, Clock, EventBus, SharedError};
use storage::SqlitePool;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};
use terminals::TerminalExited;
use terminals::wiring::TerminalHandlers;

use crate::application::commands::close_all_previews_command::CloseAllPreviewsCommand;
use crate::application::handlers::attach_run_output_handler::AttachRunOutputHandler;
use crate::application::handlers::capture_preview_handler::CapturePreviewHandler;
use crate::application::handlers::close_all_previews_handler::CloseAllPreviewsHandler;
use crate::application::handlers::close_preview_handler::ClosePreviewHandler;
use crate::application::handlers::delete_run_configuration_handler::DeleteRunConfigurationHandler;
use crate::application::handlers::forget_run_handler::ForgetRunHandler;
use crate::application::handlers::list_run_configurations_handler::ListRunConfigurationsHandler;
use crate::application::handlers::list_runs_handler::ListRunsHandler;
use crate::application::handlers::navigate_preview_handler::NavigatePreviewHandler;
use crate::application::handlers::open_preview_handler::OpenPreviewHandler;
use crate::application::handlers::read_preview_snapshot_handler::ReadPreviewSnapshotHandler;
use crate::application::handlers::record_preview_pick_handler::RecordPreviewPickHandler;
use crate::application::handlers::record_run_exit_handler::RecordRunExitHandler;
use crate::application::handlers::restart_run_handler::RestartRunHandler;
use crate::application::handlers::save_run_configuration_handler::SaveRunConfigurationHandler;
use crate::application::handlers::send_preview_annotations_handler::SendPreviewAnnotationsHandler;
use crate::application::handlers::set_preview_bounds_handler::SetPreviewBoundsHandler;
use crate::application::handlers::set_preview_visible_handler::SetPreviewVisibleHandler;
use crate::application::handlers::start_preview_picking_handler::StartPreviewPickingHandler;
use crate::application::handlers::start_run_handler::StartRunHandler;
use crate::application::handlers::stop_all_runs_handler::StopAllRunsHandler;
use crate::application::handlers::stop_preview_picking_handler::StopPreviewPickingHandler;
use crate::application::handlers::stop_run_handler::StopRunHandler;
use crate::application::handlers::suspend_previews_handler::SuspendPreviewsHandler;
use crate::application::ports::port_probe::PortProbe;
use crate::application::ports::preview_files::PreviewFiles;
use crate::application::ports::preview_host::PreviewHost;
use crate::application::ports::run_source_files::RunSourceFiles;
use crate::application::ports::run_terminals::RunTerminals;
use crate::application::ports::session_prompt::SessionPrompt;
use crate::application::ports::subagent_directory::SubagentDirectory;
use crate::application::services::preview_snapshots::PreviewSnapshots;
use crate::application::services::previews::Previews;
use crate::application::services::run_configurations::RunConfigurations;
use crate::application::services::run_detection::RunDetection;
use crate::application::services::run_launcher::RunLauncher;
use crate::application::services::run_outputs::RunOutputs;
use crate::application::services::run_registry::RunRegistry;
use crate::domain::events::preview_event::PreviewEvent;
use crate::domain::events::runs_changed::RunsChanged;
use crate::domain::model::navigation_guard::NavigationGuard;
use crate::domain::model::preview::PreviewId;
use crate::domain::repositories::run_configuration_repository::RunConfigurationRepository;
use crate::domain::services::preview_webview_label;
use crate::infrastructure::repositories::in_memory_preview_repository::InMemoryPreviewRepository;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::repositories::in_memory_run_configuration_repository::InMemoryRunConfigurationRepository;
use crate::infrastructure::repositories::in_memory_run_repository::InMemoryRunRepository;
use crate::infrastructure::repositories::sqlite_run_configuration_repository::SqliteRunConfigurationRepository;
use crate::infrastructure::services::fs_preview_files::FsPreviewFiles;
use crate::infrastructure::services::module_run_source_files::ModuleRunSourceFiles;
use crate::infrastructure::services::module_run_terminals::ModuleRunTerminals;
use crate::infrastructure::services::module_session_prompt::ModuleSessionPrompt;
use crate::infrastructure::services::module_subagent_directory::ModuleSubagentDirectory;
use crate::infrastructure::services::tcp_port_probe::TcpPortProbe;
use crate::presentation::event_handlers::on_terminal_exited;
use crate::presentation::gateways::preview_events_gateway;
use crate::presentation::gateways::preview_key_pressed_event::PreviewKeyPressedEvent;
use crate::presentation::gateways::preview_navigated_event::PreviewNavigatedEvent;
use crate::presentation::gateways::preview_picked_event::PreviewPickedEvent;
use crate::presentation::gateways::runs_changed_event::RunsChangedEvent;
use crate::presentation::gateways::runs_changed_gateway;

/// How long a restart waits for its old process to free the run's port before it takes another.
const PORT_WAIT: Duration = Duration::from_secs(3);

/// Every preview webview's label starts with this (`preview-<id>`); the `preview` capability
/// grants exactly these webviews the `pick` command.
pub const PREVIEW_LABEL_PREFIX: &str = preview_webview_label::PREFIX;

/// The name of the preview's plugin (`plugin:preview|pick`).
pub const PREVIEW_PLUGIN: &str = "preview";

/// Run configurations kept in memory (the application tests).
#[cfg(any(test, feature = "test-support"))]
pub fn in_memory_run_configurations() -> Arc<dyn RunConfigurationRepository> {
    Arc::new(InMemoryRunConfigurationRepository::default())
}

/// The label of preview `id`'s webview.
pub fn preview_label(id: PreviewId) -> String {
    preview_webview_label::of(id)
}

/// Whether `label` is a preview's webview's.
pub fn is_preview_label(label: &str) -> bool {
    preview_webview_label::preview_id(label).is_some()
}

/// The module's use cases, ready to call from entry points (Tauri commands, the preview's
/// `pick` plugin command, the `TerminalExited` event handler, the page reload).
#[derive(Clone)]
pub struct RunHandlers {
    pub list_run_configurations: ListRunConfigurationsHandler,
    pub save_run_configuration: SaveRunConfigurationHandler,
    pub delete_run_configuration: DeleteRunConfigurationHandler,
    pub list_runs: ListRunsHandler,
    pub start_run: StartRunHandler,
    pub stop_run: StopRunHandler,
    pub restart_run: RestartRunHandler,
    pub stop_all_runs: StopAllRunsHandler,
    pub forget_run: ForgetRunHandler,
    pub attach_run_output: AttachRunOutputHandler,
    /// A terminal ended (the Terminal module's `TerminalExited`).
    pub record_run_exit: RecordRunExitHandler,
    pub open_preview: OpenPreviewHandler,
    pub close_preview: ClosePreviewHandler,
    /// The app's page (re)loaded: its previews go.
    pub close_all_previews: CloseAllPreviewsHandler,
    pub set_preview_bounds: SetPreviewBoundsHandler,
    pub set_preview_visible: SetPreviewVisibleHandler,
    pub suspend_previews: SuspendPreviewsHandler,
    pub navigate_preview: NavigatePreviewHandler,
    pub start_preview_picking: StartPreviewPickingHandler,
    pub stop_preview_picking: StopPreviewPickingHandler,
    pub capture_preview: CapturePreviewHandler,
    /// A preview's page sent a pick (the `pick` plugin command).
    pub record_preview_pick: RecordPreviewPickHandler,
    pub send_preview_annotations: SendPreviewAnnotationsHandler,
    pub read_preview_snapshot: ReadPreviewSnapshotHandler,
    events: RunEvents,
}

/// The modules a run is made of, through their contracts.
pub struct RunModules<'a> {
    pub terminals: &'a TerminalHandlers,
    pub sessions: &'a SessionHandlers,
    pub agents: &'a AgentHandlers,
}

/// Builds the previews' host on the module's bus where it reports what previews do
/// (`PreviewEvent`: navigations, picks, keys).
pub type PreviewHostFactory =
    Box<dyn FnOnce(Arc<dyn EventBus<PreviewEvent>>) -> Arc<dyn PreviewHost>>;

/// What previews need from the app: their host (the window's child webviews), the folder of
/// their files (profiles, snapshots) and the ports of the app's own origin (its dev server),
/// which a preview never shows.
pub struct PreviewSetup {
    pub host: PreviewHostFactory,
    pub files_dir: PathBuf,
    pub refused_ports: Vec<u16>,
}

/// Every dependency of the module: its ports, clock and buses, and its settings (the
/// application tests pass fakes).
pub struct RunPorts {
    /// Where run configurations are saved.
    pub configurations: Arc<dyn RunConfigurationRepository>,
    pub terminals: Arc<dyn RunTerminals>,
    pub probe: Arc<dyn PortProbe>,
    pub sources: Arc<dyn RunSourceFiles>,
    pub prompt: Arc<dyn SessionPrompt>,
    pub subagents: Arc<dyn SubagentDirectory>,
    pub preview_host: Arc<dyn PreviewHost>,
    pub preview_files: Arc<dyn PreviewFiles>,
    pub clock: Arc<dyn Clock>,
    pub events: RunEvents,
    /// The ports of the app's own origin, which a preview never shows.
    pub refused_ports: Vec<u16>,
    /// How long a restart waits for its old process to free the run's port.
    pub port_wait: Duration,
}

/// The module's buses: runs changing, and what previews report.
#[derive(Clone)]
pub struct RunEvents {
    pub runs_changed: Arc<dyn EventBus<RunsChanged>>,
    pub previews: Arc<dyn EventBus<PreviewEvent>>,
}

impl RunEvents {
    /// Buses of the module's own (`RunHandlers::new`).
    fn own() -> Self {
        Self {
            runs_changed: Arc::new(BroadcastEventBus::<RunsChanged>::default()),
            previews: Arc::new(BroadcastEventBus::<PreviewEvent>::default()),
        }
    }
}

impl RunHandlers {
    /// Production: configurations saved in `pool`; runs in plain terminals of `modules`'
    /// sessions; annotations typed into their prompts, subagents named from `modules.agents`;
    /// the real port probe, and the file system through the Files module's contract. Runs and
    /// previews are reported on buses of the module's own (`events()`), the previews' host
    /// built on the second.
    pub fn new(
        pool: SqlitePool,
        modules: RunModules<'_>,
        preview: PreviewSetup,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let events = RunEvents::own();
        Self::build(RunPorts {
            configurations: Arc::new(SqliteRunConfigurationRepository::new(pool)),
            terminals: Arc::new(ModuleRunTerminals::new(modules.terminals.clone())),
            probe: Arc::new(TcpPortProbe),
            sources: Arc::new(ModuleRunSourceFiles::new(::files::wiring::file_system())),
            prompt: Arc::new(ModuleSessionPrompt::new(modules.sessions.clone())),
            subagents: Arc::new(ModuleSubagentDirectory::new(modules.agents.clone())),
            preview_host: (preview.host)(events.previews.clone()),
            preview_files: Arc::new(FsPreviewFiles::new(preview.files_dir)),
            clock,
            events,
            refused_ports: preview.refused_ports,
            port_wait: PORT_WAIT,
        })
    }

    /// Every handler, each built once, over `ports`.
    pub fn build(ports: RunPorts) -> Self {
        let RunPorts {
            configurations,
            terminals,
            probe,
            sources,
            prompt,
            subagents,
            preview_host,
            preview_files,
            clock,
            events,
            refused_ports,
            port_wait,
        } = ports;
        let configurations = RunConfigurations::new(configurations, RunDetection::new(sources));
        let registry = RunRegistry::new(
            Arc::new(InMemoryRunRepository::default()),
            events.runs_changed.clone(),
        );
        let outputs = RunOutputs::default();
        let launcher = RunLauncher::new(
            terminals,
            probe,
            outputs.clone(),
            registry.clone(),
            port_wait,
        );
        let previews = Previews::new(
            Arc::new(InMemoryPreviewRepository::default()),
            preview_host.clone(),
            NavigationGuard::refusing_ports(refused_ports),
        );
        let snapshots = PreviewSnapshots::new(preview_host, preview_files.clone());
        Self {
            list_run_configurations: ListRunConfigurationsHandler::new(configurations.clone()),
            save_run_configuration: SaveRunConfigurationHandler::new(configurations.clone()),
            delete_run_configuration: DeleteRunConfigurationHandler::new(configurations.clone()),
            list_runs: ListRunsHandler::new(registry.clone()),
            start_run: StartRunHandler::new(
                configurations.clone(),
                registry.clone(),
                launcher.clone(),
                clock.clone(),
            ),
            stop_run: StopRunHandler::new(registry.clone(), launcher.clone()),
            restart_run: RestartRunHandler::new(
                configurations,
                registry.clone(),
                launcher.clone(),
                clock.clone(),
            ),
            stop_all_runs: StopAllRunsHandler::new(registry.clone(), launcher),
            forget_run: ForgetRunHandler::new(registry.clone(), outputs.clone()),
            attach_run_output: AttachRunOutputHandler::new(registry.clone(), outputs),
            record_run_exit: RecordRunExitHandler::new(registry.clone(), clock),
            open_preview: OpenPreviewHandler::new(
                previews.clone(),
                registry,
                preview_files.clone(),
            ),
            close_preview: ClosePreviewHandler::new(previews.clone()),
            close_all_previews: CloseAllPreviewsHandler::new(previews.clone()),
            set_preview_bounds: SetPreviewBoundsHandler::new(previews.clone()),
            set_preview_visible: SetPreviewVisibleHandler::new(previews.clone()),
            suspend_previews: SuspendPreviewsHandler::new(previews.clone()),
            navigate_preview: NavigatePreviewHandler::new(previews.clone()),
            start_preview_picking: StartPreviewPickingHandler::new(previews.clone()),
            stop_preview_picking: StopPreviewPickingHandler::new(previews.clone()),
            capture_preview: CapturePreviewHandler::new(previews.clone(), snapshots.clone()),
            record_preview_pick: RecordPreviewPickHandler::new(
                previews,
                snapshots,
                events.previews.clone(),
            ),
            send_preview_annotations: SendPreviewAnnotationsHandler::new(
                prompt,
                subagents,
                preview_files.clone(),
            ),
            read_preview_snapshot: ReadPreviewSnapshotHandler::new(preview_files),
            events,
        }
    }

    /// Where runs changing and what previews report are published (subscribe to follow them).
    pub fn events(&self) -> &RunEvents {
        &self.events
    }

    /// From now on, a run's terminal that ends (`TerminalExited`) ends the run. Call once.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(
        &self,
        exits: &dyn EventBus<TerminalExited>,
    ) -> Result<(), SharedError> {
        on_terminal_exited::start(exits.subscribe(), self.record_run_exit.clone())?;
        Ok(())
    }

    /// A (re)loaded page shows no preview: the open ones close (their runs keep running; the
    /// page opens again what it shows).
    pub fn release_page(&self) {
        let previews = self.close_all_previews.handle(CloseAllPreviewsCommand);
        tracing::info!(previews, "previews closed");
    }
}

/// The `preview` plugin: its one command, `pick`, is what a previewed page's picker calls
/// (`build.rs` declares it as an inlined plugin; the `preview` capability allows it to preview
/// webviews on loopback origins only). Register it on the app builder.
pub fn preview_plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new(PREVIEW_PLUGIN)
        .invoke_handler(tauri::generate_handler![
            crate::presentation::commands::pick::pick
        ])
        .build()
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![
        RunsChangedEvent,
        PreviewNavigatedEvent,
        PreviewPickedEvent,
        PreviewKeyPressedEvent
    ]
}

/// Forwards `RunsChanged` and the preview events of the module's buses to the UI, to the app's own
/// webview (`main_webview`) only: a previewed page gets nothing. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &RunHandlers,
    main_webview: &str,
) -> Result<(), SharedError> {
    let events = &handlers.events;
    runs_changed_gateway::start(
        app.clone(),
        main_webview.to_owned(),
        events.runs_changed.subscribe(),
    )?;
    preview_events_gateway::start(
        app.clone(),
        main_webview.to_owned(),
        events.previews.subscribe(),
    )?;
    Ok(())
}
