use crate::domain::types::session_snapshot::SessionSnapshot;

/// A session was created (status `Starting`, or `Interrupted` when it brings back an entry of a
/// session set): what it was then. A new session has no terminal and works at its `cwd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCreated {
    pub session: SessionSnapshot,
}
