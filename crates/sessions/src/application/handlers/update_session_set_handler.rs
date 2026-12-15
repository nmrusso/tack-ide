use crate::application::commands::update_session_set_command::UpdateSessionSetCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::application::services::session_set_saving::SessionSetSaving;
use crate::application::validations::ids::session_set_id;
use crate::domain::types::session_error::SessionError;

/// Saves a project's open sessions (or the ones named) into an existing set, in place of what
/// it held ("save current set"), and publishes `SessionSetsChanged`; with `close_sessions` they
/// are then closed (parking). Refused like `SaveSessionSet` (nothing changed), and with
/// `SessionSetNotFound` when the set is gone.
///
/// Blocking (writes the database, stops processes): async entry points run it on a blocking
/// thread, which is why it is `Clone`.
#[derive(Clone)]
pub struct UpdateSessionSetHandler {
    saving: SessionSetSaving,
}

impl UpdateSessionSetHandler {
    pub(crate) fn new(saving: SessionSetSaving) -> Self {
        Self { saving }
    }

    pub fn handle(&self, command: UpdateSessionSetCommand) -> Result<SessionSetView, SessionError> {
        let id = session_set_id(&command.set_id)?;
        let set = {
            let changes = self.saving.changes();
            let _changing = changes.lock();
            let mut set = self
                .saving
                .sets()
                .get(id)?
                .ok_or(SessionError::SessionSetNotFound(id))?;
            let members = self
                .saving
                .members(set.project_id(), command.session_ids.as_deref())?;
            let changed = set.replace_sessions(&members, command.layout_json, changes.now())?;
            self.saving.store(set.clone(), changed)?;
            set
        };
        tracing::info!(set_id = %set.id(), sessions = set.entries().len(), "session set updated");
        if command.close_sessions {
            self.saving.park(&set);
        }
        Ok(SessionSetView::from(&set))
    }
}
