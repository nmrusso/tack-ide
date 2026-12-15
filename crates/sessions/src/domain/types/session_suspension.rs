use crate::domain::events::session_status_changed::SessionStatusChanged;
use crate::domain::events::session_suspended::SessionSuspended;
use crate::domain::types::terminal_ref::TerminalRef;

/// What suspending a session did: it was suspended, its CLI (when live) was interrupted, and
/// that CLI's terminal must be stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSuspension {
    pub suspended: SessionSuspended,
    pub interrupted: Option<SessionStatusChanged>,
    pub to_stop: Option<TerminalRef>,
}
