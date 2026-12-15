//! Builds the Pulls module: the `CodeHost` over the user's `gh` CLI, the Changes module's git
//! (`Git`) and git state watch (`GitStateWatcher`), where work happens from the Session and
//! Agents modules, and every handler. The composition root manages `PullHandlers` as Tauri
//! state, registers `ui_events()`, then (once the app is set up) calls `restrict_roots_to`,
//! `start_event_handlers` with the Session and Agents buses, `forward_events_to_ui` and
//! `start_polling` (keeping the returned job until exit). News is published on the module's
//! own bus (`changed()`).

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use agents::AgentEvent;
use agents::wiring::AgentHandlers;
use changes::{Git, GitStateWatcher};
use sessions::SessionEvent;
use sessions::wiring::SessionHandlers;
use shared::{
    BroadcastEventBus, Clock, EventBus, KnownRoots, ProcessEnvironment, RootAllowList, SharedError,
};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::handlers::pull_request_for_handler::PullRequestForHandler;
use crate::application::handlers::refresh_due_pull_requests_handler::RefreshDuePullRequestsHandler;
use crate::application::handlers::refresh_pull_request_handler::RefreshPullRequestHandler;
use crate::application::handlers::sync_tracked_worktrees_handler::SyncTrackedWorktreesHandler;
use crate::application::ports::code_host::CodeHost;
use crate::application::ports::work_locations::WorkLocations;
use crate::application::services::branch_lookup::BranchLookup;
use crate::application::services::pull_request_fetcher::PullRequestFetcher;
use crate::application::services::tracked_pull_requests::TrackedPullRequests;
use crate::application::services::worktree_branches::WorktreeBranches;
use crate::domain::events::pull_request_changed::PullRequestChanged;
use crate::infrastructure::jobs::pull_request_polling_job::PullRequestPollingJob;
use crate::infrastructure::services::gh_cli::GhCli;
use crate::infrastructure::services::gh_cli_code_host::GhCliCodeHost;
use crate::infrastructure::services::module_work_locations::ModuleWorkLocations;
use crate::presentation::event_handlers::on_agent_event;
use crate::presentation::event_handlers::on_session_event;
use crate::presentation::gateways::pull_request_changed_event::PullRequestChangedEvent;
use crate::presentation::gateways::pull_request_changed_gateway;

/// How long one `gh` call may take before it is killed.
const GH_TIMEOUT: Duration = Duration::from_secs(20);
/// How long one `git` call may take (which worktree and branch a folder is on).
const GIT_TIMEOUT: Duration = Duration::from_secs(10);
/// How often the polling job looks for due branches (a git change is acted on within it).
pub const POLL_TICK: Duration = Duration::from_secs(2);

/// The module's use cases, ready to call from entry points (Tauri commands, event handlers, the
/// polling job).
#[derive(Clone)]
pub struct PullHandlers {
    pub pull_request_for: PullRequestForHandler,
    pub refresh_pull_request: RefreshPullRequestHandler,
    pub refresh_due_pull_requests: RefreshDuePullRequestsHandler,
    pub sync_tracked_worktrees: SyncTrackedWorktreesHandler,
    roots: RootAllowList,
    changed: Arc<dyn EventBus<PullRequestChanged>>,
}

/// Every port of the module: the code host, git, the git state watch, where work happens, the
/// clock and where news is published (`PullHandlers::new` passes the real ones and the module's
/// own bus; the tests pass fakes).
pub struct PullPorts {
    pub host: Arc<dyn CodeHost>,
    pub git: Arc<dyn Git>,
    pub watcher: Arc<dyn GitStateWatcher>,
    pub locations: Arc<dyn WorkLocations>,
    pub clock: Arc<dyn Clock>,
    pub changed: Arc<dyn EventBus<PullRequestChanged>>,
}

impl PullHandlers {
    /// Production: `gh` found on the `PATH` of `environment` (the user's login environment),
    /// git from `PATH` (the Changes module's), the git state watched with `notify`, and work
    /// followed in the open sessions and their listed subagents. News is published on a bus
    /// of the module's own (`changed()`).
    pub fn new(
        sessions: SessionHandlers,
        agents: AgentHandlers,
        environment: Arc<dyn ProcessEnvironment>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::build(PullPorts {
            host: gh_code_host(PathBuf::from("gh"), environment, GH_TIMEOUT),
            git: changes::wiring::restricted_cli_git(GIT_TIMEOUT),
            watcher: changes::wiring::git_state_watcher(),
            locations: Arc::new(ModuleWorkLocations::new(sessions, agents)),
            clock,
            changed: Arc::new(BroadcastEventBus::<PullRequestChanged>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: PullPorts) -> Self {
        let roots = RootAllowList::default();
        let tracked = TrackedPullRequests::new(ports.clock);
        let branches = WorktreeBranches::new(ports.git);
        let lookup = BranchLookup::new(branches.clone(), tracked.clone());
        let fetcher = PullRequestFetcher::new(ports.host, tracked.clone(), ports.changed.clone());
        Self {
            pull_request_for: PullRequestForHandler::new(
                lookup.clone(),
                tracked.clone(),
                fetcher.clone(),
                roots.clone(),
            ),
            refresh_pull_request: RefreshPullRequestHandler::new(
                lookup,
                fetcher.clone(),
                roots.clone(),
            ),
            refresh_due_pull_requests: RefreshDuePullRequestsHandler::new(
                branches.clone(),
                tracked.clone(),
                fetcher,
            ),
            sync_tracked_worktrees: SyncTrackedWorktreesHandler::new(
                ports.locations,
                branches,
                ports.watcher,
                tracked,
            ),
            roots,
            changed: ports.changed,
        }
    }

    /// Where `PullRequestChanged` is published (subscribe to follow the pull requests).
    pub fn changed(&self) -> &dyn EventBus<PullRequestChanged> {
        self.changed.as_ref()
    }

    /// From now on only `known` folders are served (open projects' and live sessions'
    /// folders); until then any absolute folder is.
    pub fn restrict_roots_to(&self, known: Arc<dyn KnownRoots>) {
        self.roots.restrict_to(known);
    }

    /// Subscribes now: sessions and subagents moving (Session and Agents buses) re-sync the
    /// tracked worktrees. Call once, on the async runtime's side.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(
        &self,
        session_events: &dyn EventBus<SessionEvent>,
        agent_events: &dyn EventBus<AgentEvent>,
    ) -> Result<(), SharedError> {
        on_session_event::start(
            session_events.subscribe(),
            self.sync_tracked_worktrees.clone(),
        )?;
        on_agent_event::start(
            agent_events.subscribe(),
            self.sync_tracked_worktrees.clone(),
        )
    }

    /// Tracks where work is now, then refreshes due pull requests every `every` until the
    /// returned job stops (or is dropped).
    ///
    /// # Errors
    ///
    /// The OS error when the job's thread cannot be started.
    pub fn start_polling(&self, every: Duration) -> io::Result<PullRequestPolling> {
        PullRequestPollingJob::start(
            self.sync_tracked_worktrees.clone(),
            self.refresh_due_pull_requests.clone(),
            every,
        )
        .map(|job| PullRequestPolling { job })
    }
}

/// The running polling job.
pub struct PullRequestPolling {
    job: PullRequestPollingJob,
}

impl PullRequestPolling {
    /// Ends the job (a refresh under way is not waited for). Idempotent.
    pub fn stop(&self) {
        self.job.stop();
    }
}

/// The `CodeHost` over the `gh` CLI at `program` (a bare name is looked up on the `PATH` of
/// `environment` at each call; tests pass a fake script's path), each call killed past
/// `timeout`.
pub fn gh_code_host(
    program: PathBuf,
    environment: Arc<dyn ProcessEnvironment>,
    timeout: Duration,
) -> Arc<dyn CodeHost> {
    Arc::new(GhCliCodeHost::new(GhCli::new(
        program,
        environment,
        timeout,
    )))
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![PullRequestChangedEvent]
}

/// Forwards `PullRequestChanged` from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &PullHandlers,
) -> Result<(), SharedError> {
    pull_request_changed_gateway::start(app.clone(), handlers.changed.subscribe())
}
