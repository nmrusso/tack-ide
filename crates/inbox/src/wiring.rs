//! Builds the Inbox module: the in-memory request repository and every handler, answering
//! through the Provider module's `HookDecisions` (the app's `HookListener::decisions()`),
//! describing requesting subagents from the Agents module and knowing each open session's CLI
//! from the Session module.
//!
//! The composition root manages `InboxHandlers` as Tauri state, registers `ui_events()`, then
//! (once the app is set up) calls `start_event_handlers` with the activity source,
//! `track_sessions` with the Session module's bus, `notify_subagent_requests` and
//! `forward_events_to_ui`. Changes are
//! published on the module's own bus (`changed()`). The subscribers run
//! on the current Tokio runtime (the app enters Tauri's first); outside one, they are refused
//! (`SharedError::NoAsyncRuntime`).
//!
//! With the `test-support` feature (tests only, enabled from `[dev-dependencies]`), the ports
//! have test defaults (`InboxPorts::with_defaults`) and the commands only the module's own event
//! handlers send are exported.

use std::sync::Arc;

use agents::wiring::AgentHandlers;
use providers::{ActivitySource, HookDecisions};
use sessions::wiring::SessionHandlers;
use sessions::{AttentionNotifier, SessionEvent};
use shared::{BroadcastEventBus, Clock, EventBus, SharedError};
use tauri::{AppHandle, Runtime};
use tauri_specta::{Events, collect_events};

use crate::application::handlers::answer_pending_request_handler::AnswerPendingRequestHandler;
use crate::application::handlers::forget_session_requests_handler::ForgetSessionRequestsHandler;
use crate::application::handlers::list_pending_requests_handler::ListPendingRequestsHandler;
use crate::application::handlers::notify_subagent_request_handler::NotifySubagentRequestHandler;
use crate::application::handlers::record_request_activity_handler::RecordRequestActivityHandler;
use crate::application::handlers::track_session_waiting_handler::TrackSessionWaitingHandler;
use crate::application::ports::session_providers::SessionProviders;
use crate::application::ports::subagent_attention::SubagentAttention;
use crate::application::ports::subagent_directory::SubagentDirectory;
use crate::application::ports::subagent_waits::SubagentWaits;
use crate::application::services::pending_requests::PendingRequests;
use crate::domain::events::pending_requests_changed::PendingRequestsChanged;
use crate::infrastructure::repositories::in_memory_session_requests_repository::InMemorySessionRequestsRepository;
use crate::infrastructure::services::module_session_providers::ModuleSessionProviders;
use crate::infrastructure::services::module_subagent_attention::ModuleSubagentAttention;
use crate::infrastructure::services::module_subagent_directory::ModuleSubagentDirectory;
use crate::infrastructure::services::module_subagent_waits::ModuleSubagentWaits;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::no_session_providers::NoSessionProviders;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::no_subagent_directory::NoSubagentDirectory;
#[cfg(any(test, feature = "test-support"))]
use crate::infrastructure::services::no_subagent_waits::NoSubagentWaits;
use crate::presentation::event_handlers::on_activity_reported;
use crate::presentation::event_handlers::on_session_closed;
use crate::presentation::event_handlers::on_session_status_changed;
use crate::presentation::event_handlers::on_session_stopped;
use crate::presentation::event_handlers::on_subagent_request_arrived;
use crate::presentation::gateways::pending_requests_changed_event::PendingRequestsChangedEvent;
use crate::presentation::gateways::pending_requests_changed_gateway;

/// The module's use cases, ready to call from entry points (Tauri commands, event handlers).
#[derive(Clone)]
pub struct InboxHandlers {
    pub record_request_activity: RecordRequestActivityHandler,
    pub answer_pending_request: AnswerPendingRequestHandler,
    pub list_pending_requests: ListPendingRequestsHandler,
    pub track_session_waiting: TrackSessionWaitingHandler,
    pub forget_session_requests: ForgetSessionRequestsHandler,
    requests: PendingRequests,
    changed: Arc<dyn EventBus<PendingRequestsChanged>>,
}

/// Every port of the module: how a waiting hook is answered, what a requesting subagent was
/// asked to do, who is told which subagents wait, which CLI each open session runs, the clock and where changes are published
/// (`InboxHandlers::new` passes the real ones and the module's own bus; the tests pass fakes).
pub struct InboxPorts {
    pub decisions: Arc<dyn HookDecisions>,
    pub agents: Arc<dyn SubagentDirectory>,
    pub waits: Arc<dyn SubagentWaits>,
    pub sessions: Arc<dyn SessionProviders>,
    pub clock: Arc<dyn Clock>,
    pub changed: Arc<dyn EventBus<PendingRequestsChanged>>,
}

#[cfg(any(test, feature = "test-support"))]
impl InboxPorts {
    /// Test defaults around the given ports: subagents have no description, nobody is
    /// told which ones wait and no session is known (no Codex session is listed as waiting).
    pub fn with_defaults(
        decisions: Arc<dyn HookDecisions>,
        clock: Arc<dyn Clock>,
        changed: Arc<dyn EventBus<PendingRequestsChanged>>,
    ) -> Self {
        Self {
            decisions,
            agents: Arc::new(NoSubagentDirectory),
            waits: Arc::new(NoSubagentWaits),
            sessions: Arc::new(NoSessionProviders),
            clock,
            changed,
        }
    }
}

impl InboxHandlers {
    /// Production: requests answered through `decisions`, a requesting subagent described by
    /// what it was asked to do (Agents module, which is told which ones wait), a waiting Codex session listed to be opened
    /// (Session module). Changes are published on a bus of the module's own (`changed()`).
    pub fn new(
        agents: AgentHandlers,
        sessions: SessionHandlers,
        decisions: Arc<dyn HookDecisions>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::build(InboxPorts {
            decisions,
            agents: Arc::new(ModuleSubagentDirectory::new(agents.clone())),
            waits: Arc::new(ModuleSubagentWaits::new(agents)),
            sessions: Arc::new(ModuleSessionProviders::new(sessions)),
            clock,
            changed: Arc::new(BroadcastEventBus::<PendingRequestsChanged>::default()),
        })
    }

    /// Builds every handler, once, on `ports`.
    pub fn build(ports: InboxPorts) -> Self {
        let InboxPorts {
            decisions,
            agents,
            waits,
            sessions,
            clock,
            changed,
        } = ports;
        let requests = PendingRequests::new(
            Arc::new(InMemorySessionRequestsRepository::default()),
            clock,
            changed.clone(),
            decisions,
            waits,
        );
        Self {
            record_request_activity: RecordRequestActivityHandler::new(requests.clone(), agents),
            answer_pending_request: AnswerPendingRequestHandler::new(requests.clone()),
            list_pending_requests: ListPendingRequestsHandler::new(requests.clone()),
            track_session_waiting: TrackSessionWaitingHandler::new(requests.clone(), sessions),
            forget_session_requests: ForgetSessionRequestsHandler::new(requests.clone()),
            requests,
            changed,
        }
    }

    /// Where `PendingRequestsChanged` is published (subscribe to follow the inbox).
    pub fn changed(&self) -> &dyn EventBus<PendingRequestsChanged> {
        self.changed.as_ref()
    }

    /// Subscribes now and records every session's reported activity from then on. Call once,
    /// before any session starts.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn start_event_handlers(&self, activity: &dyn ActivitySource) -> Result<(), SharedError> {
        on_activity_reported::start(activity.subscribe(), self.record_request_activity.clone())?;
        Ok(())
    }

    /// Shows a system notification for every new request of a subagent while the user looks
    /// elsewhere, once, through the Session module's rules and `notifier` (the app's one:
    /// `sessions::wiring::os_notifier`, its plugin registered by the caller).
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn notify_subagent_requests(
        &self,
        sessions: SessionHandlers,
        notifier: Arc<dyn AttentionNotifier>,
    ) -> Result<(), SharedError> {
        self.notify_subagent_requests_with(Arc::new(ModuleSubagentAttention::new(
            sessions, notifier,
        )))
    }

    /// `notify_subagent_requests` through any `SubagentAttention` (tests use a fake).
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn notify_subagent_requests_with(
        &self,
        attention: Arc<dyn SubagentAttention>,
    ) -> Result<(), SharedError> {
        on_subagent_request_arrived::start(
            self.changed.subscribe(),
            NotifySubagentRequestHandler::new(self.requests.clone(), attention),
        )?;
        Ok(())
    }

    /// Subscribes now to the Session module's bus: a session's waiting (Codex), its CLI
    /// no longer running and its closing.
    /// Call once, before any session starts.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside an async runtime (the subscribers run on its blocking
    /// pool).
    pub fn track_sessions(
        &self,
        session_events: &dyn EventBus<SessionEvent>,
    ) -> Result<(), SharedError> {
        on_session_status_changed::start(
            session_events.subscribe(),
            self.track_session_waiting.clone(),
        )?;
        on_session_stopped::start(
            session_events.subscribe(),
            self.forget_session_requests.clone(),
        )?;
        on_session_closed::start(
            session_events.subscribe(),
            self.forget_session_requests.clone(),
        )?;
        Ok(())
    }
}

/// The module's typed Tauri events, for `tauri_specta::Builder::events`.
pub fn ui_events() -> Events {
    collect_events![PendingRequestsChangedEvent]
}

/// Forwards inbox changes from the bus to the UI. Call after `mount_events`.
///
/// # Errors
///
/// `NoAsyncRuntime` when called outside an async runtime.
pub fn forward_events_to_ui<R: Runtime>(
    app: &AppHandle<R>,
    handlers: &InboxHandlers,
) -> Result<(), SharedError> {
    pending_requests_changed_gateway::start(app.clone(), handlers.changed.subscribe())?;
    Ok(())
}
