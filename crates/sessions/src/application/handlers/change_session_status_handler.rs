use crate::application::commands::change_session_status_command::ChangeSessionStatusCommand;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::terminal_ref::TerminalRef;

/// Applies a reported status; publishes `SessionStatusChanged` when it changed. Reports for a
/// closed session, or from a terminal that is not the session's current one, change nothing.
#[derive(Clone)]
pub struct ChangeSessionStatusHandler {
    changes: SessionChanges,
}

impl ChangeSessionStatusHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, command: ChangeSessionStatusCommand) -> Result<(), SessionError> {
        let id = command.session_id;
        let reported_by = command.terminal_id.map(TerminalRef::new);

        let _changing = self.changes.lock();
        let mut session = self.changes.find(id)?;
        if let Some(changed) =
            session.change_status(command.status, reported_by.as_ref(), self.changes.now())
        {
            tracing::info!(session_id = %id, status = ?changed.status, "session status changed");
            self.changes.save(session)?;
            self.changes.publish(changed);
        }
        Ok(())
    }
}
