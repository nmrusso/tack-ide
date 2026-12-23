use crate::domain::model::session::Session;
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

/// A change made in place by `SessionRepository::update`: returns whether what is saved of the
/// session changed (the entity's methods say so).
pub(crate) type SessionChange<'a> = Box<dyn FnOnce(&mut Session) -> bool + 'a>;

/// Port: where sessions live. Reads see the sessions saved by this run (open and closed) and
/// the ones a previous run left open. A save that cannot be persisted changes nothing and fails
/// with `StorageReadOnly` (the database only accepts reads) or `Storage`.
pub(crate) trait SessionRepository: Send + Sync {
    fn save(&self, session: Session) -> Result<(), SessionError>;

    /// Changes session `id` where it lives (no copy): `change` tells whether what is saved of
    /// it changed, and only then is it written. `SessionNotFound` when there is none.
    ///
    /// Unlike `save`, a change whose write fails is kept (the error says it was not saved):
    /// it follows what its running CLI does, which happened anyway. The session is then
    /// written at its next save or update, whatever they change.
    fn update(&self, id: SessionId, change: SessionChange<'_>) -> Result<(), SessionError>;

    fn get(&self, id: SessionId) -> Option<Session>;

    /// Session `id` was closed, or there never was one. `false` for an open one and whenever it
    /// cannot be told: one a previous run left open that could not be loaded is not in `get` nor
    /// `all`, and is not closed. May ask the database (blocking).
    fn is_known_closed(&self, id: SessionId) -> bool;

    fn all(&self) -> Vec<Session>;

    /// Shows `visit` every session (no copy), in no particular order. Keep it short: nothing
    /// else reads or changes sessions meanwhile.
    fn visit(&self, visit: &mut dyn FnMut(&Session));
}
