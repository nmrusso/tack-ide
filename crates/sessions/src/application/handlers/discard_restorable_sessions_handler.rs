use std::collections::HashSet;

use crate::application::commands::discard_restorable_sessions_command::DiscardRestorableSessionsCommand;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Closes sessions the previous run left open that the user chose not to restore (as if the
/// user closed them: they are not offered again). Every listed session is checked first: an
/// unknown, closed or already restored one refuses the whole command, changing nothing.
#[derive(Clone)]
pub struct DiscardRestorableSessionsHandler {
    changes: SessionChanges,
}

impl DiscardRestorableSessionsHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, command: DiscardRestorableSessionsCommand) -> Result<(), SessionError> {
        let mut ids = Vec::with_capacity(command.session_ids.len());
        let mut seen = HashSet::new();
        for raw in &command.session_ids {
            let id = session_id(raw)?;
            if !seen.insert(id) {
                return Err(SessionError::DuplicateSession(raw.clone()));
            }
            ids.push(id);
        }

        let _changing = self.changes.lock();
        let now = self.changes.now();
        let mut sessions = Vec::with_capacity(ids.len());
        for id in ids {
            let session = self.changes.find(id)?;
            // Checked on a copy: nothing is saved unless every one can be discarded.
            session.clone().discard(now)?;
            sessions.push(session);
        }
        for mut session in sessions {
            let closed = session.discard(now)?;
            self.changes.save(session)?;
            self.changes.publish(closed);
            tracing::info!(session_id = %closed.session_id, "restorable session discarded");
        }
        Ok(())
    }
}
