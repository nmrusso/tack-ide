use std::sync::Arc;

use crate::application::commands::rename_session_set_command::RenameSessionSetCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::session_set_id;
use crate::domain::model::session_set_name::SessionSetName;
use crate::domain::repositories::session_set_repository::SessionSetRepository;
use crate::domain::types::session_error::SessionError;

/// Renames a session set and publishes `SessionSetsChanged` (nothing when the name is the
/// same). Refused when the name is not valid or the set is gone.
#[derive(Clone)]
pub struct RenameSessionSetHandler {
    changes: SessionChanges,
    sets: Arc<dyn SessionSetRepository>,
}

impl RenameSessionSetHandler {
    pub(crate) fn new(changes: SessionChanges, sets: Arc<dyn SessionSetRepository>) -> Self {
        Self { changes, sets }
    }

    pub fn handle(&self, command: RenameSessionSetCommand) -> Result<SessionSetView, SessionError> {
        let id = session_set_id(&command.set_id)?;
        let name = SessionSetName::new(&command.name)?;
        let _changing = self.changes.lock();
        let mut set = self
            .sets
            .get(id)?
            .ok_or(SessionError::SessionSetNotFound(id))?;
        if let Some(changed) = set.rename(name) {
            self.sets.save(set.clone())?;
            self.changes.publish(changed);
        }
        Ok(SessionSetView::from(&set))
    }
}
