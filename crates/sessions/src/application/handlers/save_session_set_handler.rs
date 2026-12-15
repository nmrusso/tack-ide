use crate::application::commands::save_session_set_command::SaveSessionSetCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::application::services::session_set_saving::SessionSetSaving;
use crate::application::validations::ids::project_id;
use crate::domain::model::session_set::SessionSet;
use crate::domain::model::session_set_name::SessionSetName;
use crate::domain::types::session_error::SessionError;

/// Saves a project's open sessions (or the ones named) as a new session set and publishes
/// `SessionSetsChanged`; with `close_sessions` they are then closed (parking). Refused, nothing
/// saved or closed, when the name is not valid, a session is named twice, unknown, closed or of
/// another project, or there is none.
///
/// Blocking (writes the database, stops processes): async entry points run it on a blocking
/// thread, which is why it is `Clone`.
#[derive(Clone)]
pub struct SaveSessionSetHandler {
    saving: SessionSetSaving,
}

impl SaveSessionSetHandler {
    pub(crate) fn new(saving: SessionSetSaving) -> Self {
        Self { saving }
    }

    pub fn handle(&self, command: SaveSessionSetCommand) -> Result<SessionSetView, SessionError> {
        let project_id = project_id(&command.project_id)?;
        let name = SessionSetName::new(&command.name)?;
        let set = {
            let changes = self.saving.changes();
            let _changing = changes.lock();
            let members = self
                .saving
                .members(project_id, command.session_ids.as_deref())?;
            let (set, changed) = SessionSet::save(
                project_id,
                name,
                &members,
                command.layout_json,
                changes.now(),
            )?;
            self.saving.store(set.clone(), changed)?;
            set
        };
        tracing::info!(set_id = %set.id(), %project_id, sessions = set.entries().len(), "session set saved");
        if command.close_sessions {
            self.saving.park(&set);
        }
        Ok(SessionSetView::from(&set))
    }
}
