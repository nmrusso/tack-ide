use std::sync::Arc;

use crate::application::commands::suspend_project_sessions_command::SuspendProjectSessionsCommand;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::project_id;
use crate::domain::types::session_error::SessionError;

/// Suspends every open session of a project (`Session::suspend`): publishes `StatusChanged`
/// (a live CLI is interrupted) and `Suspended` for each, then stops their terminals — all of
/// those collected, even when saving one session failed (that error is returned after). The
/// sessions stay open and are offered by `ListRestorableSessions`. Returns how many it suspended.
#[derive(Clone)]
pub struct SuspendProjectSessionsHandler {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
}

impl SuspendProjectSessionsHandler {
    pub(crate) fn new(changes: SessionChanges, terminals: Arc<dyn SessionTerminals>) -> Self {
        Self { changes, terminals }
    }

    pub fn handle(&self, command: SuspendProjectSessionsCommand) -> Result<usize, SessionError> {
        let project_id = project_id(&command.project_id)?;
        let mut failure = None;
        let mut suspended = 0;
        let mut to_stop = Vec::new();
        {
            let _changing = self.changes.lock();
            let now = self.changes.now();
            for mut session in self.changes.open_sessions() {
                if !session.belongs_to(project_id) {
                    continue;
                }
                let Some(suspension) = session.suspend(now) else {
                    continue;
                };
                // Its CLI is stopped whatever happens to its row.
                to_stop.extend(suspension.to_stop);
                if let Err(error) = self.changes.save(session) {
                    tracing::warn!(error = %shared::error_chain(&error), %project_id, "cannot save a suspended session");
                    failure.get_or_insert(error);
                    continue;
                }
                if let Some(interrupted) = suspension.interrupted {
                    self.changes.publish(interrupted);
                }
                self.changes.publish(suspension.suspended);
                suspended += 1;
            }
        }
        tracing::info!(%project_id, suspended, "project sessions suspended");
        for terminal in to_stop {
            if let Err(error) = self.terminals.stop(&terminal) {
                tracing::warn!(error = %shared::error_chain(&error), %terminal, "cannot stop the terminal of a suspended session");
            }
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(suspended),
        }
    }
}
