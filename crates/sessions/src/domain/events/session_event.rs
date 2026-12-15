use crate::domain::events::provider_session_bound::ProviderSessionBound;
use crate::domain::events::session_attention_requested::SessionAttentionRequested;
use crate::domain::events::session_closed::SessionClosed;
use crate::domain::events::session_created::SessionCreated;
use crate::domain::events::session_location_changed::SessionLocationChanged;
use crate::domain::events::session_renamed::SessionRenamed;
use crate::domain::events::session_sets_changed::SessionSetsChanged;
use crate::domain::events::session_status_changed::SessionStatusChanged;
use crate::domain::events::session_suspended::SessionSuspended;
use crate::domain::events::session_work_context_changed::SessionWorkContextChanged;

/// Every event of the Session module, on one bus so subscribers see them in the order they
/// happened (a session's `Created` always before its first `StatusChanged`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEvent {
    /// Boxed: it carries a snapshot of the session, much bigger than the other events.
    Created(Box<SessionCreated>),
    Renamed(SessionRenamed),
    StatusChanged(SessionStatusChanged),
    Closed(SessionClosed),
    Suspended(SessionSuspended),
    LocationChanged(SessionLocationChanged),
    WorkContextChanged(SessionWorkContextChanged),
    ProviderSessionBound(ProviderSessionBound),
    AttentionRequested(SessionAttentionRequested),
    /// A project's session sets changed (not a change of any session).
    SetsChanged(SessionSetsChanged),
}

impl From<SessionCreated> for SessionEvent {
    fn from(event: SessionCreated) -> Self {
        Self::Created(Box::new(event))
    }
}

impl From<SessionRenamed> for SessionEvent {
    fn from(event: SessionRenamed) -> Self {
        Self::Renamed(event)
    }
}

impl From<SessionStatusChanged> for SessionEvent {
    fn from(event: SessionStatusChanged) -> Self {
        Self::StatusChanged(event)
    }
}

impl From<SessionClosed> for SessionEvent {
    fn from(event: SessionClosed) -> Self {
        Self::Closed(event)
    }
}

impl From<SessionSuspended> for SessionEvent {
    fn from(event: SessionSuspended) -> Self {
        Self::Suspended(event)
    }
}

impl From<SessionLocationChanged> for SessionEvent {
    fn from(event: SessionLocationChanged) -> Self {
        Self::LocationChanged(event)
    }
}

impl From<ProviderSessionBound> for SessionEvent {
    fn from(event: ProviderSessionBound) -> Self {
        Self::ProviderSessionBound(event)
    }
}

impl From<SessionAttentionRequested> for SessionEvent {
    fn from(event: SessionAttentionRequested) -> Self {
        Self::AttentionRequested(event)
    }
}

impl From<SessionWorkContextChanged> for SessionEvent {
    fn from(event: SessionWorkContextChanged) -> Self {
        Self::WorkContextChanged(event)
    }
}

impl From<SessionSetsChanged> for SessionEvent {
    fn from(event: SessionSetsChanged) -> Self {
        Self::SetsChanged(event)
    }
}
