use std::sync::Arc;

use crate::application::commands::restart_session_command::RestartSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::application::ports::session_output::SessionOutput;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::session_launcher::SessionLauncher;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Starts a session's CLI again as a new CLI session: `Starting`, its running terminal (if any)
/// stopped, then a new terminal like `CreateSession`. Refused for closed or starting sessions.
///
/// Blocking (starts a process): async entry points run it on a blocking thread, which is why it
/// is `Clone`.
#[derive(Clone)]
pub struct RestartSessionHandler {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
    launcher: SessionLauncher,
}

impl RestartSessionHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        terminals: Arc<dyn SessionTerminals>,
        launcher: SessionLauncher,
    ) -> Self {
        Self {
            changes,
            terminals,
            launcher,
        }
    }

    pub fn handle(
        &self,
        command: RestartSessionCommand,
        output: Arc<dyn SessionOutput>,
    ) -> Result<SessionView, SessionError> {
        let id = session_id(&command.session_id)?;
        let (session, to_stop) = {
            let _changing = self.changes.lock();
            let mut session = self.changes.find(id)?;
            let (to_stop, changed) = session.restart(self.changes.now())?;
            // An older app may have saved it without a name: it restarts with a default one.
            let renamed = session.name_if_unnamed(
                self.changes
                    .default_name(session.project_id(), session.provider()),
            );
            self.changes.save(session.clone())?;
            self.changes.publish(changed);
            if let Some(renamed) = renamed {
                self.changes.publish(renamed);
            }
            (session, to_stop)
        };
        if let Some(terminal) = to_stop
            && let Err(error) = self.terminals.stop(&terminal)
        {
            tracing::warn!(error = %shared::error_chain(&error), %terminal, "cannot stop the previous terminal of a restarted session");
        }
        tracing::info!(session_id = %id, "session restarting");

        let launched = self
            .launcher
            .launch(&session.launch(command.cols, command.rows), output)?;
        Ok(SessionView::from(&launched))
    }
}
