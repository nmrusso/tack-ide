use crate::application::commands::save_session_for_later_command::SaveSessionForLaterCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::application::services::session_set_saving::SessionSetSaving;
use crate::application::validations::ids::session_id;
use crate::domain::model::session_set::SessionSet;
use crate::domain::types::session_error::SessionError;

/// Saves one open session for later (`SessionSet::save_for_later`, under its own name), publishes
/// `SessionSetsChanged`, then closes that session only. Refused, nothing saved or closed, when it
/// is unknown or closed, or when either step cannot be saved: a session is never closed without
/// its saved copy, nor left open with one.
///
/// Blocking (writes the database, stops a process): async entry points run it on a blocking
/// thread, which is why it is `Clone`.
#[derive(Clone)]
pub struct SaveSessionForLaterHandler {
    saving: SessionSetSaving,
}

impl SaveSessionForLaterHandler {
    pub(crate) fn new(saving: SessionSetSaving) -> Self {
        Self { saving }
    }

    pub fn handle(
        &self,
        command: SaveSessionForLaterCommand,
    ) -> Result<SessionSetView, SessionError> {
        let id = session_id(&command.session_id)?;
        let set = {
            let changes = self.saving.changes();
            let _changing = changes.lock();
            let mut session = changes.find(id)?;
            // An older app may have saved it without a name.
            session.name_if_unnamed(changes.default_name(session.project_id(), session.provider()));
            let (set, changed) = SessionSet::save_for_later(&session, changes.now())?;
            self.saving.store(set.clone(), changed)?;
            set
        };
        self.saving.close_saved(&set, id)?;
        tracing::info!(set_id = %set.id(), session_id = %id, "session saved for later");
        Ok(SessionSetView::from(&set))
    }
}
