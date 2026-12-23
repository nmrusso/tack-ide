//! Builds the Session module: the session store (SQLite), the adapters onto the Project,
//! Provider, Terminal, Settings and Changes modules, and every handler. The composition root
//! manages `SessionHandlers` as Tauri state, registers `ui_events()`, then (once the app is set
//! up, inside its async runtime) calls `start_event_handlers`, `start_activity_tracking`,
//! `start_attention_notifications` (after registering `tauri-plugin-notification`) and
//! `forward_events_to_ui`, and starts the jobs (`start_output_tracking`,
//! `start_location_polling`), whose handles it stops at exit. The module publishes on its own
//! bus; other modules subscribe to `events()`.
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), sessions can
//! also be kept in memory with test defaults for the ports (`SessionPorts::in_memory`), their
//! activity read from any feed (`start_activity_tracking_from`, `session_activity_feed`) and
//! attention notified through any notifier (`notify_session_attention`).

use std::io;
use std::sync::Arc;
use std::time::Duration;

use projects::ProjectClosed;
use projects::wiring::ProjectHandlers;
use providers::ActivitySource;
use providers::wiring::ProviderHandlers;
use settings::wiring::SettingsHandlers;
use shared::{BroadcastEventBus, Clock, EventBus, SharedError};
use storage::SqlitePool;
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};
use terminals::TerminalExited;
use terminals::wiring::TerminalHandlers;

use crate::application::commands::interrupt_sessions_command::InterruptSessionsCommand;
use crate::application::commands::release_session_outputs_command::ReleaseSessionOutputsCommand;
use crate::application::handlers::attach_session_output_handler::AttachSessionOutputHandler;
use crate::application::handlers::bind_provider_session_handler::BindProviderSessionHandler;
use crate::application::handlers::change_session_status_handler::ChangeSessionStatusHandler;
use crate::application::handlers::close_session_handler::CloseSessionHandler;
use crate::application::handlers::create_session_handler::CreateSessionHandler;
use crate::application::handlers::delete_session_set_handler::DeleteSessionSetHandler;
use crate::application::handlers::discard_restorable_sessions_handler::DiscardRestorableSessionsHandler;
use crate::application::handlers::find_session_project_handler::FindSessionProjectHandler;
use crate::application::handlers::find_session_provider_handler::FindSessionProviderHandler;
use crate::application::handlers::interrupt_sessions_handler::InterruptSessionsHandler;
use crate::application::handlers::is_session_gone_handler::IsSessionGoneHandler;
use crate::application::handlers::list_open_sessions_handler::ListOpenSessionsHandler;
use crate::application::handlers::list_restorable_sessions_handler::ListRestorableSessionsHandler;
use crate::application::handlers::list_session_folders_handler::ListSessionFoldersHandler;
use crate::application::handlers::list_session_processes_handler::ListSessionProcessesHandler;
use crate::application::handlers::list_session_sets_handler::ListSessionSetsHandler;
use crate::application::handlers::next_waiting_session_handler::NextWaitingSessionHandler;
use crate::application::handlers::notify_session_attention_handler::NotifySessionAttentionHandler;
use crate::application::handlers::poll_session_locations_handler::PollSessionLocationsHandler;
use crate::application::handlers::release_session_outputs_handler::ReleaseSessionOutputsHandler;
use crate::application::handlers::rename_session_handler::RenameSessionHandler;
use crate::application::handlers::rename_session_set_handler::RenameSessionSetHandler;
use crate::application::handlers::reorder_sessions_handler::ReorderSessionsHandler;
use crate::application::handlers::report_session_activity_handler::ReportSessionActivityHandler;
use crate::application::handlers::restart_session_handler::RestartSessionHandler;
use crate::application::handlers::restore_session_handler::RestoreSessionHandler;
use crate::application::handlers::restore_session_set_handler::RestoreSessionSetHandler;
use crate::application::handlers::resync_session_activity_handler::ResyncSessionActivityHandler;
use crate::application::handlers::save_session_for_later_handler::SaveSessionForLaterHandler;
use crate::application::handlers::save_session_set_handler::SaveSessionSetHandler;
use crate::application::handlers::send_to_session_handler::SendToSessionHandler;
use crate::application::handlers::session_location_handler::SessionLocationHandler;
use crate::application::handlers::set_active_session_handler::SetActiveSessionHandler;
use crate::application::handlers::set_notification_texts_handler::SetNotificationTextsHandler;
use crate::application::handlers::set_window_focus_handler::SetWindowFocusHandler;
use crate::application::handlers::suggest_session_name_handler::SuggestSessionNameHandler;
use crate::application::handlers::suspend_project_sessions_handler::SuspendProjectSessionsHandler;
use crate::application::handlers::track_session_output_handler::TrackSessionOutputHandler;
use crate::application::handlers::update_session_set_handler::UpdateSessionSetHandler;
use crate::application::ports::attention_notifier::AttentionNotifier;
use crate::application::ports::branch_lookup::BranchLookup;
use crate::application::ports::launch_options_memory::LaunchOptionsMemory;
use crate::application::ports::project_roots::ProjectRoots;
use crate::application::ports::project_worktrees::ProjectWorktrees;
use crate::application::ports::provider_session_discovery::ProviderSessionDiscovery;
use crate::application::ports::session_activity_feed::SessionActivityFeed;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::attention_preferences::AttentionPreferences;
use crate::application::services::restore_check::RestoreCheck;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::session_closing::SessionClosing;
use crate::application::services::session_launcher::SessionLauncher;
use crate::application::services::session_outputs::SessionOutputs;
use crate::application::services::session_set_saving::SessionSetSaving;
use crate::application::services::work_attribution::WorkAttribution;
use crate::domain::events::session_event::SessionEvent;
use crate::domain::repositories::session_repository::SessionRepository;
use crate::domain::repositories::session_set_repository::SessionSetRepository;
use crate::domain::types::activity_timings::ActivityTimings;
use crate::infrastructure::jobs::session_location_job::SessionLocationJob;
use crate::infrastructure::jobs::session_output_job::SessionOutputJob;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::repositories::in_memory_session_repository::InMemorySessionRepository;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::repositories::in_memory_session_set_repository::InMemorySessionSetRepository;
use crate::infrastructure::repositories::sqlite_session_repository::SqliteSessionRepository;
use crate::infrastructure::repositories::sqlite_session_set_repository::SqliteSessionSetRepository;
use crate::infrastructure::services::module_branch_lookup::ModuleBranchLookup;
use crate::infrastructure::services::module_launch_options_memory::ModuleLaunchOptionsMemory;
use crate::infrastructure::services::module_project_roots::ModuleProjectRoots;
use crate::infrastructure::services::module_project_worktrees::ModuleProjectWorktrees;
use crate::infrastructure::services::module_provider_session_discovery::ModuleProviderSessionDiscovery;
use crate::infrastructure::services::module_session_terminals::ModuleSessionTerminals;
use crate::infrastructure::services::provider_session_activity_feed::ProviderSessionActivityFeed;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::unknown_branches::UnknownBranches;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::unknown_project_worktrees::UnknownProjectWorktrees;
use crate::presentation::event_handlers::on_activity_reported;
use crate::presentation::event_handlers::on_project_closed;
use crate::presentation::event_handlers::on_session_attention_requested;
use crate::presentation::event_handlers::on_session_status_changed;
use crate::presentation::event_handlers::on_terminal_exited;
use crate::presentation::gateways::focus_session_event::FocusSessionEvent;
use crate::presentation::gateways::notification_click_gateway;
use crate::presentation::gateways::os_attention_notifier::OsAttentionNotifier;
use crate::presentation::gateways::session_changed_event::SessionChangedEvent;
use crate::presentation::gateways::session_changed_gateway;
use crate::presentation::gateways::session_sets_changed_event::SessionSetsChangedEvent;
use crate::presentation::gateways::window_focus_gateway;

/// How often the terminals' output activity is looked at (`start_output_tracking`).
pub const OUTPUT_POLL: Duration = Duration::from_millis(500);

/// How often the folder of the CLIs followed through their process (Codex) is looked at
/// (`start_location_polling`).
pub const LOCATION_POLL: Duration = Duration::from_secs(2);

/// How long `send_to_session` waits between a pasted message and the Enter that submits it, so
/// the CLI has read the paste as one before the key comes.
pub const SUBMIT_PAUSE: Duration = Duration::from_millis(120);

/// How long the git call behind `session_location` may take before it is killed.
pub const BRANCH_TIMEOUT: Duration = Duration::from_secs(3);

/// The module's use cases, ready to call from entry points (Tauri commands, event handlers).
#[derive(Clone)]
pub struct SessionHandlers {
    pub create_session: CreateSessionHandler,
    /// The default name a new session would get now (the New session dialog shows it).
    pub suggest_session_name: SuggestSessionNameHandler,
    pub rename_session: RenameSessionHandler,
    pub close_session: CloseSessionHandler,
    pub reorder_sessions: ReorderSessionsHandler,
    pub restart_session: RestartSessionHandler,
    pub change_session_status: ChangeSessionStatusHandler,
    pub suspend_project_sessions: SuspendProjectSessionsHandler,
    pub list_open_sessions: ListOpenSessionsHandler,
    /// The folders the open sessions work in (the app's allow-list of roots).
    pub list_session_folders: ListSessionFoldersHandler,
    /// The open sessions with their CLI's pid (other modules: Resources).
    pub list_session_processes: ListSessionProcessesHandler,
    pub list_restorable_sessions: ListRestorableSessionsHandler,
    pub restore_session: RestoreSessionHandler,
    pub discard_restorable_sessions: DiscardRestorableSessionsHandler,
    pub bind_provider_session: BindProviderSessionHandler,
    pub interrupt_sessions: InterruptSessionsHandler,
    /// The module's own bus, for its event handlers.
    events: Arc<dyn EventBus<SessionEvent>>,
    pub next_waiting_session: NextWaitingSessionHandler,
    pub report_session_activity: ReportSessionActivityHandler,
    pub track_session_output: TrackSessionOutputHandler,
    pub set_active_session: SetActiveSessionHandler,
    pub set_notification_texts: SetNotificationTextsHandler,
    pub set_window_focus: SetWindowFocusHandler,
    pub session_location: SessionLocationHandler,
    pub release_session_outputs: ReleaseSessionOutputsHandler,
    /// Streams a running session to a page that did not start it.
    pub attach_session_output: AttachSessionOutputHandler,
    pub resync_session_activity: ResyncSessionActivityHandler,
    /// Where the CLIs followed through their process (Codex) work now.
    pub poll_session_locations: PollSessionLocationsHandler,
    /// The project of a session, by id (other modules).
    pub find_session_project: FindSessionProjectHandler,
    pub is_session_gone: IsSessionGoneHandler,
    /// The provider a session runs (the Inbox module asks it when a session waits).
    pub find_session_provider: FindSessionProviderHandler,
    /// Writes a message to a session's CLI (other modules: a review; the UI's `type_into_session`).
    pub send_to_session: SendToSessionHandler,
    /// Session sets: a project's sessions put away under a name and brought back.
    pub save_session_set: SaveSessionSetHandler,
    /// One session put away and closed (a set of kind `single`).
    pub save_session_for_later: SaveSessionForLaterHandler,
    pub update_session_set: UpdateSessionSetHandler,
    pub rename_session_set: RenameSessionSetHandler,
    pub delete_session_set: DeleteSessionSetHandler,
    pub list_session_sets: ListSessionSetsHandler,
    pub restore_session_set: RestoreSessionSetHandler,
    /// What `NotifySessionAttention` (built when notifications start: its notifier needs the
    /// app) shares with the handlers.
    changes: SessionChanges,
    preferences: Arc<AttentionPreferences>,
}

/// Where sessions and session sets are kept.
pub struct SessionStore {
    sessions: Arc<dyn SessionRepository>,
    sets: Arc<dyn SessionSetRepository>,
}

impl SessionStore {
    /// Saved in `pool` (`sessions`, `session_sets`), across restarts: the sessions a previous
    /// run left open are loaded now (blocking), not running (see `Session::from_previous_run`);
    /// saves fail with `StorageReadOnly` when the database only accepts reads.
    pub fn sqlite(pool: SqlitePool) -> Self {
        Self {
            sessions: Arc::new(SqliteSessionRepository::load(pool.clone())),
            sets: Arc::new(SqliteSessionSetRepository::new(pool)),
        }
    }

    /// In memory only (the application tests).
    #[cfg(any(test, feature = "test-support"))]
    pub fn in_memory() -> Self {
        Self {
            sessions: Arc::new(InMemorySessionRepository::default()),
            sets: Arc::new(InMemorySessionSetRepository::default()),
        }
    }
}

/// Every port of the module and the settings it runs with: where sessions are kept, the
/// projects' roots and worktrees, the terminals the CLIs run in, the CLIs' own session ids,
/// the launch options remembered, the branch of a folder, the activity timings, the clock and
/// where `SessionEvent`s are published (`SessionPorts::new` fills the real ones and the
/// module's own bus; the tests pass fakes).
pub struct SessionPorts {
    pub store: SessionStore,
    pub projects: Arc<dyn ProjectRoots>,
    pub worktrees: Arc<dyn ProjectWorktrees>,
    pub terminals: Arc<dyn SessionTerminals>,
    pub discovery: Arc<dyn ProviderSessionDiscovery>,
    pub launch_options: Arc<dyn LaunchOptionsMemory>,
    pub branches: Arc<dyn BranchLookup>,
    pub timings: ActivityTimings,
    pub clock: Arc<dyn Clock>,
    pub events: Arc<dyn EventBus<SessionEvent>>,
}

impl SessionPorts {
    /// Production: sessions are saved in `pool` (`SessionStore::sqlite`: loaded now, blocking);
    /// projects, providers and terminals are the given modules' handlers (clones share their
    /// state); Codex session ids are discovered by the providers' `LocateProviderSession`; the
    /// last launch options per project and provider are remembered in `settings`; work is
    /// attributed to (and new sessions get) the projects' worktrees; a folder's branch comes
    /// from the Changes module's git reader (`git` on `PATH`, killed past `BRANCH_TIMEOUT`);
    /// default activity timings. Events are published on a bus of the module's own.
    pub fn new(
        pool: SqlitePool,
        projects: &ProjectHandlers,
        providers: &ProviderHandlers,
        terminals: &TerminalHandlers,
        settings: &SettingsHandlers,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            store: SessionStore::sqlite(pool),
            projects: Arc::new(ModuleProjectRoots::new(projects.clone())),
            worktrees: Arc::new(ModuleProjectWorktrees::new(projects.clone())),
            terminals: Arc::new(ModuleSessionTerminals::new(
                providers.clone(),
                terminals.clone(),
            )),
            discovery: Arc::new(ModuleProviderSessionDiscovery::new(providers.clone())),
            launch_options: Arc::new(ModuleLaunchOptionsMemory::new(settings.clone())),
            branches: Arc::new(ModuleBranchLookup::new(
                ::changes::wiring::restricted_cli_git(BRANCH_TIMEOUT),
            )),
            timings: ActivityTimings::default(),
            clock,
            events: Arc::new(BroadcastEventBus::<SessionEvent>::default()),
        }
    }

    /// Sessions in memory only, with the given `ProjectRoots`, `SessionTerminals` and
    /// `ProviderSessionDiscovery` (the tests' fakes): no worktrees (every project outside git),
    /// launch options remembered in an in-memory Settings module, no branch for any folder,
    /// default activity timings. Replace any port with struct update syntax.
    #[cfg(any(test, feature = "test-support"))]
    pub fn in_memory(
        projects: Arc<dyn ProjectRoots>,
        terminals: Arc<dyn SessionTerminals>,
        discovery: Arc<dyn ProviderSessionDiscovery>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<SessionEvent>>,
    ) -> Self {
        Self {
            store: SessionStore::in_memory(),
            projects,
            worktrees: Arc::new(UnknownProjectWorktrees),
            terminals,
            discovery,
            launch_options: Arc::new(ModuleLaunchOptionsMemory::new(SettingsHandlers::in_memory())),
            branches: Arc::new(UnknownBranches),
            timings: ActivityTimings::default(),
            clock,
            events,
        }
    }
}

impl SessionHandlers {
    /// Production: `build` on `SessionPorts::new` (sessions saved in `pool`, the given modules'
    /// handlers behind the ports).
    pub fn new(
        pool: SqlitePool,
        projects: &ProjectHandlers,
        providers: &ProviderHandlers,
        terminals: &TerminalHandlers,
        settings: &SettingsHandlers,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::build(SessionPorts::new(
            pool, projects, providers, terminals, settings, clock,
        ))
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: SessionPorts) -> Self {
        let changes = SessionChanges::new(ports.store.sessions, ports.clock, ports.events.clone());
        let outputs = SessionOutputs::default();
        let launcher =
            SessionLauncher::new(changes.clone(), ports.terminals.clone(), outputs.clone());
        let check = RestoreCheck::new(ports.projects.clone());
        let preferences = Arc::new(AttentionPreferences::default());
        let attribution = WorkAttribution::new(ports.worktrees.clone());
        let closing = SessionClosing::new(changes.clone(), ports.terminals.clone());
        let sets = ports.store.sets;
        let saving = SessionSetSaving::new(changes.clone(), sets.clone(), closing.clone());
        Self {
            save_session_set: SaveSessionSetHandler::new(saving.clone()),
            save_session_for_later: SaveSessionForLaterHandler::new(saving.clone()),
            update_session_set: UpdateSessionSetHandler::new(saving.clone()),
            rename_session_set: RenameSessionSetHandler::new(changes.clone(), sets.clone()),
            delete_session_set: DeleteSessionSetHandler::new(changes.clone(), sets.clone()),
            is_session_gone: IsSessionGoneHandler::new(changes.clone(), sets.clone()),
            list_session_sets: ListSessionSetsHandler::new(sets),
            restore_session_set: RestoreSessionSetHandler::new(saving, ports.projects.clone()),
            restore_session: RestoreSessionHandler::new(
                changes.clone(),
                ports.projects.clone(),
                check.clone(),
                launcher.clone(),
            ),
            list_restorable_sessions: ListRestorableSessionsHandler::new(changes.clone(), check),
            discard_restorable_sessions: DiscardRestorableSessionsHandler::new(changes.clone()),
            bind_provider_session: BindProviderSessionHandler::new(
                changes.clone(),
                ports.discovery,
            ),
            interrupt_sessions: InterruptSessionsHandler::new(changes.clone()),
            events: ports.events,
            create_session: CreateSessionHandler::new(
                changes.clone(),
                ports.projects.clone(),
                ports.worktrees.clone(),
                launcher.clone(),
                ports.launch_options,
            ),
            suggest_session_name: SuggestSessionNameHandler::new(changes.clone()),
            rename_session: RenameSessionHandler::new(changes.clone()),
            close_session: CloseSessionHandler::new(closing),
            reorder_sessions: ReorderSessionsHandler::new(changes.clone()),
            restart_session: RestartSessionHandler::new(
                changes.clone(),
                ports.terminals.clone(),
                launcher,
            ),
            change_session_status: ChangeSessionStatusHandler::new(changes.clone()),
            suspend_project_sessions: SuspendProjectSessionsHandler::new(
                changes.clone(),
                ports.terminals.clone(),
            ),
            list_open_sessions: ListOpenSessionsHandler::new(changes.clone()),
            list_session_processes: ListSessionProcessesHandler::new(
                changes.clone(),
                ports.terminals.clone(),
                ports.projects.clone(),
            ),
            list_session_folders: ListSessionFoldersHandler::new(
                changes.clone(),
                ports.projects,
                ports.worktrees,
            ),
            next_waiting_session: NextWaitingSessionHandler::new(changes.clone()),
            report_session_activity: ReportSessionActivityHandler::new(
                changes.clone(),
                ports.timings,
                attribution.clone(),
            ),
            poll_session_locations: PollSessionLocationsHandler::new(
                changes.clone(),
                ports.terminals.clone(),
                attribution,
            ),
            find_session_project: FindSessionProjectHandler::new(changes.clone()),
            find_session_provider: FindSessionProviderHandler::new(changes.clone()),
            send_to_session: SendToSessionHandler::new(
                changes.clone(),
                ports.terminals.clone(),
                SUBMIT_PAUSE,
            ),
            track_session_output: TrackSessionOutputHandler::new(
                changes.clone(),
                ports.terminals,
                ports.timings,
            ),
            release_session_outputs: ReleaseSessionOutputsHandler::new(outputs.clone()),
            attach_session_output: AttachSessionOutputHandler::new(changes.clone(), outputs),
            resync_session_activity: ResyncSessionActivityHandler::new(changes.clone()),
            set_active_session: SetActiveSessionHandler::new(preferences.clone()),
            set_notification_texts: SetNotificationTextsHandler::new(preferences.clone()),
            set_window_focus: SetWindowFocusHandler::new(preferences.clone()),
            session_location: SessionLocationHandler::new(changes.clone(), ports.branches),
            changes,
            preferences,
        }
    }

    /// Where `SessionEvent`s are published (subscribe to follow the sessions).
    pub fn events(&self) -> &dyn EventBus<SessionEvent> {
        self.events.as_ref()
    }

    /// `NotifySessionAttention` through `notifier` (the app's, `os_notifier`, or the tests' fake):
    /// for the sessions that ask for attention (`start_attention_notifications`) and for other
    /// modules' (the Inbox module's requests of subagents).
    pub fn notify_session_attention(
        &self,
        notifier: Arc<dyn AttentionNotifier>,
    ) -> NotifySessionAttentionHandler {
        NotifySessionAttentionHandler::new(self.changes.clone(), self.preferences.clone(), notifier)
    }

    /// Session status from what the CLIs report (`source`: the Provider module's hooks and
    /// `notify`). Call once, before any session starts The fallback, output activity, is
    /// `start_output_tracking`.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_activity_tracking(
        &self,
        source: Arc<dyn ActivitySource>,
    ) -> Result<(), SharedError> {
        self.track_activity_from(&ProviderSessionActivityFeed::new(source))
    }

    /// `start_activity_tracking` from any `SessionActivityFeed` (the tests' own feed).
    #[cfg(any(test, feature = "test-support"))]
    pub fn start_activity_tracking_from(
        &self,
        feed: &dyn SessionActivityFeed,
    ) -> Result<(), SharedError> {
        self.track_activity_from(feed)
    }

    fn track_activity_from(&self, feed: &dyn SessionActivityFeed) -> Result<(), SharedError> {
        on_activity_reported::start(
            feed.subscribe(),
            self.report_session_activity.clone(),
            self.resync_session_activity.clone(),
        )
    }

    /// Session status from the terminals' output activity, looked at every `every`
    /// (`OUTPUT_POLL` in the app): the fallback for what the CLIs do not report. Runs on a thread
    /// of its own until the returned job stops (or is dropped). Call once.
    ///
    /// # Errors
    ///
    /// The OS error when the job's thread cannot be started.
    pub fn start_output_tracking(&self, every: Duration) -> io::Result<SessionOutputTracking> {
        SessionOutputJob::start(self.track_session_output.clone(), every)
            .map(|job| SessionOutputTracking { job })
    }

    /// Follows the CLIs that do not report their folder with every step (Codex) through their
    /// process's folder, looked at every `every` (`LOCATION_POLL` in the app). Runs on a thread
    /// of its own until the returned job stops (or is dropped). Call once.
    ///
    /// # Errors
    ///
    /// The OS error when the job's thread cannot be started.
    pub fn start_location_polling(&self, every: Duration) -> io::Result<SessionLocationPolling> {
        SessionLocationJob::start(self.poll_session_locations.clone(), every)
            .map(|job| SessionLocationPolling { job })
    }

    /// OS notifications (`tauri-plugin-notification`, registered by the caller first) for the
    /// sessions that ask for attention while the user looks elsewhere (another session, or another
    /// app: the window's focus is followed); a click activates the session (`focus-session`).
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime.
    pub fn start_attention_notifications<R: Runtime>(
        &self,
        app: &AppHandle<R>,
    ) -> Result<(), SharedError> {
        notification_click_gateway::start(app.clone());
        window_focus_gateway::start(app, self.set_window_focus.clone());
        let notifier = os_notifier(app);
        on_session_attention_requested::start(
            self.events.subscribe(),
            self.notify_session_attention(notifier),
        )
    }

    /// Subscribes now and reacts on the blocking pool from then on: a terminal's exit marks its
    /// session exited; a closed project closes its sessions; a session that starts running gets its
    /// CLI session id bound when the CLI chose it (Codex). Call once, before any session starts.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(
        &self,
        terminal_exits: &dyn EventBus<TerminalExited>,
        project_closed: &dyn EventBus<ProjectClosed>,
    ) -> Result<(), SharedError> {
        on_terminal_exited::start(
            terminal_exits.subscribe(),
            self.change_session_status.clone(),
        )?;
        on_project_closed::start(
            project_closed.subscribe(),
            self.suspend_project_sessions.clone(),
        )?;
        on_session_status_changed::start(
            self.events.subscribe(),
            self.bind_provider_session.clone(),
        )
    }

    /// A (re)loaded page holds no session output channel: the previous page's are released (the
    /// CLIs keep running; the new page attaches again with `attach_session_output`).
    pub fn release_page(&self) {
        self.release_session_outputs
            .handle(ReleaseSessionOutputsCommand);
    }

    /// The app's exit, before the terminals are killed: every live session is saved
    /// `Interrupted` (still open, offered for restore on the next start), so the exit of its
    /// killed terminal does not mark it exited.
    pub fn shutdown(&self) {
        let interrupted = self.interrupt_sessions.handle(InterruptSessionsCommand);
        tracing::info!(
            interrupted_sessions = interrupted,
            "sessions left open for restore"
        );
    }
}

/// The running output-activity job (`start_output_tracking`).
pub struct SessionOutputTracking {
    job: SessionOutputJob,
}

impl SessionOutputTracking {
    /// Ends the job and waits for a tick under way. Idempotent.
    pub fn stop(&self) {
        self.job.stop();
    }
}

/// The running location-polling job (`start_location_polling`).
pub struct SessionLocationPolling {
    job: SessionLocationJob,
}

impl SessionLocationPolling {
    /// Ends the job and waits for a poll under way. Idempotent.
    pub fn stop(&self) {
        self.job.stop();
    }
}

/// `SessionActivityFeed` over the Provider module's `ActivitySource` (what
/// `start_activity_tracking` reads; the tests read it themselves).
#[cfg(any(test, feature = "test-support"))]
pub fn session_activity_feed(source: Arc<dyn ActivitySource>) -> Arc<dyn SessionActivityFeed> {
    Arc::new(ProviderSessionActivityFeed::new(source))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![
        SessionChangedEvent,
        SessionSetsChangedEvent,
        FocusSessionEvent
    ]
}

/// Forwards session events from the module's bus to the UI (a move with the branch
/// `session_location` finds). Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &SessionHandlers,
) -> Result<(), SharedError> {
    session_changed_gateway::start(
        app.clone(),
        handlers.events.subscribe(),
        handlers.session_location.clone(),
    )
}

/// The app's one OS notifier (`tauri-plugin-notification`, registered by the caller first): the
/// session a notice names travels with it, so a click activates that session. Other modules
/// notify through it (the Agents module's silent subagents).
pub fn os_notifier<R: Runtime>(app: &AppHandle<R>) -> Arc<dyn AttentionNotifier> {
    Arc::new(OsAttentionNotifier::new(app.clone()))
}
