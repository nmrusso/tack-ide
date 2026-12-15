use crate::application::queries::next_waiting_session_query::NextWaitingSessionQuery;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// The id of the next open session waiting for the user, in tab order after the active one
/// (wrapping around, the active one excluded); `None` when no other session waits. An active id
/// the app does not know counts as no active session.
#[derive(Clone)]
pub struct NextWaitingSessionHandler {
    changes: SessionChanges,
}

impl NextWaitingSessionHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, query: NextWaitingSessionQuery) -> Result<Option<String>, SessionError> {
        let active = query
            .active_session_id
            .as_deref()
            .map(session_id)
            .transpose()?;
        let open = self.changes.open_sessions();
        let start = active
            .and_then(|active| open.iter().position(|session| session.id() == active))
            .map_or(0, |index| index + 1);
        let next = open
            .iter()
            .cycle()
            .skip(start)
            .take(open.len())
            .filter(|session| Some(session.id()) != active)
            .find(|session| session.is_waiting_for_user());
        Ok(next.map(|session| session.id().to_string()))
    }
}
