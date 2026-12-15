use crate::domain::events::session_status_changed::SessionStatusChanged;

/// What a session did with the terminal its CLI was just started in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalAttachment {
    /// It runs there now.
    Attached(SessionStatusChanged),
    /// That terminal already exited (its exit arrived before the start finished): nothing to do.
    AlreadyExited,
    /// The session does not want it (closed meanwhile): the caller must stop it.
    Refused,
}
