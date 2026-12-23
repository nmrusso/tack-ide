use std::sync::{Arc, Mutex, MutexGuard};

use projects::ProjectId;
use providers::ProviderKind;
use shared::{Clock, EventBus, MutexExt, Timestamp};

use crate::application::services::default_name_reservation::{
    DefaultNameReservation, ReservedNames,
};
use crate::domain::events::session_event::SessionEvent;
use crate::domain::model::session::Session;
use crate::domain::model::session_name::SessionName;
use crate::domain::repositories::session_repository::SessionRepository;
use crate::domain::services::default_session_name;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::status_update::StatusUpdate;
use crate::domain::types::terminal_ref::TerminalRef;
use shared::SessionId;

/// What every handler that changes sessions shares: the repository, the clock, the event bus
/// and one lock, held while a session is loaded, changed and saved, so concurrent entry points
/// (a command, a terminal's exit) never overwrite each other's change. Never held while a
/// terminal starts.
#[derive(Clone)]
pub(crate) struct SessionChanges {
    repository: Arc<dyn SessionRepository>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventBus<SessionEvent>>,
    lock: Arc<Mutex<()>>,
    /// Default names held by sessions being created (not saved yet).
    reserved_names: ReservedNames,
}

impl SessionChanges {
    pub(crate) fn new(
        repository: Arc<dyn SessionRepository>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<SessionEvent>>,
    ) -> Self {
        Self {
            repository,
            clock,
            events,
            lock: Arc::new(Mutex::new(())),
            reserved_names: ReservedNames::default(),
        }
    }

    /// Hold it while loading, changing and saving.
    pub(crate) fn lock(&self) -> MutexGuard<'_, ()> {
        self.lock.lock_unpoisoned()
    }

    pub(crate) fn now(&self) -> Timestamp {
        self.clock.now()
    }

    pub(crate) fn find(&self, id: SessionId) -> Result<Session, SessionError> {
        self.repository
            .get(id)
            .ok_or_else(|| SessionError::SessionNotFound(id))
    }

    /// It is not open and never will be by itself (`SessionRepository::is_known_closed`).
    pub(crate) fn is_known_closed(&self, id: SessionId) -> bool {
        self.repository.is_known_closed(id)
    }

    /// Every session this run knows (open and closed), in no particular order.
    pub(crate) fn all(&self) -> Vec<Session> {
        self.repository.all()
    }

    /// Every open session, in tab order.
    pub(crate) fn open_sessions(&self) -> Vec<Session> {
        let mut open: Vec<Session> = self
            .repository
            .all()
            .into_iter()
            .filter(Session::is_open)
            .collect();
        open.sort_by_key(|session| (session.tab_order(), session.created_at(), session.id()));
        open
    }

    /// The default name of a new session of `provider` in `project_id` (none of its open
    /// sessions has it, nor a session being created holds it). Hold the lock.
    pub(crate) fn default_name(
        &self,
        project_id: ProjectId,
        provider: ProviderKind,
    ) -> SessionName {
        let open = self.open_sessions();
        let reserved = self.reserved_names.lock_unpoisoned().clone();
        default_session_name::next(
            provider,
            open.iter()
                .filter(|session| session.belongs_to(project_id))
                .filter_map(Session::name)
                .chain(
                    reserved
                        .iter()
                        .filter(|(project, _)| *project == project_id)
                        .map(|(_, name)| name),
                ),
        )
    }

    /// The default name of a session of `provider` in `project_id` that is being created,
    /// held until the reservation is dropped (after the session is saved), so a concurrent
    /// creation does not get it too. Hold the lock.
    pub(crate) fn reserve_default_name(
        &self,
        project_id: ProjectId,
        provider: ProviderKind,
    ) -> DefaultNameReservation {
        DefaultNameReservation::hold(
            project_id,
            self.default_name(project_id, provider),
            self.reserved_names.clone(),
        )
    }

    /// Every session whose CLI runs now (open and running), with its terminal: read in place,
    /// no session copied. In no particular order.
    pub(crate) fn running_terminals(&self) -> Vec<(SessionId, TerminalRef)> {
        let mut running = Vec::new();
        self.repository.visit(&mut |session| {
            if let Some(terminal) = session.live_terminal() {
                running.push((session.id(), terminal.clone()));
            }
        });
        running
    }

    /// Fails (changing nothing) when the session cannot be persisted.
    pub(crate) fn save(&self, session: Session) -> Result<(), SessionError> {
        self.repository.save(session)
    }

    /// Changes session `id` in place: `change` returns whether what is saved of it changed
    /// (then it is written). Hold the lock. A failed write keeps the change
    /// (`SessionRepository::update`).
    pub(crate) fn update(
        &self,
        id: SessionId,
        change: impl FnOnce(&mut Session) -> bool,
    ) -> Result<(), SessionError> {
        self.repository.update(id, Box::new(change))
    }

    pub(crate) fn publish(&self, event: impl Into<SessionEvent>) {
        self.events.publish(event.into());
    }

    /// The status change, then the attention it asks for (if any).
    pub(crate) fn publish_update(&self, update: StatusUpdate) {
        tracing::info!(
            session_id = %update.changed.session_id,
            status = ?update.changed.status,
            "session status changed"
        );
        self.publish(update.changed);
        if let Some(attention) = update.attention {
            self.publish(attention);
        }
    }
}
