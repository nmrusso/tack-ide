use std::sync::Arc;

use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

/// Closing a session (`Session::close`): saved closed, `SessionClosed` published, then its
/// terminal (its whole process session) stopped. Closing a closed session does nothing. Shared
/// by closing one and parking a set. Takes the lock itself: never call it holding it.
#[derive(Clone)]
pub(crate) struct SessionClosing {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
}

impl SessionClosing {
    pub(crate) fn new(changes: SessionChanges, terminals: Arc<dyn SessionTerminals>) -> Self {
        Self { changes, terminals }
    }

    pub(crate) fn close(&self, id: SessionId) -> Result<(), SessionError> {
        let to_stop = {
            let _changing = self.changes.lock();
            let mut session = self.changes.find(id)?;
            let Some((closed, to_stop)) = session.close(self.changes.now()) else {
                return Ok(());
            };
            self.changes.save(session)?;
            self.changes.publish(closed);
            to_stop
        };
        tracing::info!(session_id = %id, "session closed");
        match to_stop {
            Some(terminal) => self.terminals.stop(&terminal),
            None => Ok(()),
        }
    }
}
