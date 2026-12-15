use crate::application::commands::resync_session_activity_command::ResyncSessionActivityCommand;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::types::session_error::SessionError;

/// After lost reports: every live session whose status came from its CLI's reports goes back to
/// its terminal output (`Session::forget_reported_activity`) until its CLI reports again, so a
/// lost `Stop` cannot leave it working forever. Returns how many it resynced.
#[derive(Clone)]
pub struct ResyncSessionActivityHandler {
    changes: SessionChanges,
}

impl ResyncSessionActivityHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, command: ResyncSessionActivityCommand) -> Result<usize, SessionError> {
        let _changing = self.changes.lock();
        let mut resynced = 0;
        for mut session in self.changes.open_sessions() {
            if session.forget_reported_activity() {
                self.changes.save(session)?;
                resynced += 1;
            }
        }
        tracing::warn!(
            skipped = command.skipped,
            resynced,
            "session activity lost; statuses follow the terminals' output until the next report"
        );
        Ok(resynced)
    }
}
