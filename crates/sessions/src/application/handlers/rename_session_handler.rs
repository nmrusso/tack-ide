use crate::application::commands::rename_session_command::RenameSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::session_id;
use crate::domain::model::session_name::SessionName;
use crate::domain::types::session_error::SessionError;

/// Renames an open session; publishes `SessionRenamed` when the name changed. Claude gets the
/// name with `--name` on its next launch.
#[derive(Clone)]
pub struct RenameSessionHandler {
    changes: SessionChanges,
}

impl RenameSessionHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, command: RenameSessionCommand) -> Result<SessionView, SessionError> {
        let id = session_id(&command.session_id)?;
        let name = SessionName::new(&command.name)?;

        let _changing = self.changes.lock();
        let mut session = self.changes.find(id)?;
        if let Some(renamed) = session.rename(name)? {
            self.changes.save(session.clone())?;
            self.changes.publish(renamed);
            tracing::info!(session_id = %id, "session renamed");
        }
        Ok(SessionView::from(&session))
    }
}
