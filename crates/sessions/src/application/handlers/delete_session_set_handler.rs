use std::sync::Arc;

use crate::application::commands::delete_session_set_command::DeleteSessionSetCommand;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::session_set_id;
use crate::domain::repositories::session_set_repository::SessionSetRepository;
use crate::domain::types::session_error::SessionError;

/// Deletes a session set and publishes `SessionSetsChanged`; its sessions (open or not) are not
/// touched. Refused with `SessionSetNotFound` when it is gone.
#[derive(Clone)]
pub struct DeleteSessionSetHandler {
    changes: SessionChanges,
    sets: Arc<dyn SessionSetRepository>,
}

impl DeleteSessionSetHandler {
    pub(crate) fn new(changes: SessionChanges, sets: Arc<dyn SessionSetRepository>) -> Self {
        Self { changes, sets }
    }

    pub fn handle(&self, command: DeleteSessionSetCommand) -> Result<(), SessionError> {
        let id = session_set_id(&command.set_id)?;
        let _changing = self.changes.lock();
        let set = self
            .sets
            .get(id)?
            .ok_or(SessionError::SessionSetNotFound(id))?;
        let changed = set.delete();
        self.sets.delete(id)?;
        self.changes.publish(changed);
        tracing::info!(set_id = %id, "session set deleted");
        Ok(())
    }
}
