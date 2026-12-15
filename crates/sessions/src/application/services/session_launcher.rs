use std::sync::Arc;

use crate::application::ports::session_output::SessionOutput;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::session_outputs::SessionOutputs;
use crate::domain::model::session::Session;
use crate::domain::types::launch_failure::LaunchFailure;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::session_launch::SessionLaunch;
use crate::domain::types::terminal_attachment::TerminalAttachment;
use crate::domain::types::terminal_ref::TerminalRef;
use shared::SessionId;

/// Starts a `Starting` session's CLI and records how it went: `Running` in its new terminal,
/// or `Failed` with the reason. Shared by create and restart.
#[derive(Clone)]
pub(crate) struct SessionLauncher {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
    outputs: SessionOutputs,
}

impl SessionLauncher {
    pub(crate) fn new(
        changes: SessionChanges,
        terminals: Arc<dyn SessionTerminals>,
        outputs: SessionOutputs,
    ) -> Self {
        Self {
            changes,
            terminals,
            outputs,
        }
    }

    /// Blocking (the terminal starts here). Returns the session as it is afterwards.
    pub(crate) fn launch(
        &self,
        launch: &SessionLaunch,
        output: Arc<dyn SessionOutput>,
    ) -> Result<Session, SessionError> {
        let output = self.outputs.track(launch.session_id, output);
        let started = self.terminals.start(launch, output);
        let terminal = started.as_ref().ok().cloned();
        let (session, to_stop) = match self.record(launch.session_id, started) {
            Ok(recorded) => recorded,
            Err(error) => {
                // Not recorded (the session is gone, or the change cannot be saved): no session
                // owns that terminal.
                if let Some(terminal) = terminal {
                    tracing::warn!(session_id = %launch.session_id, %terminal, error = %shared::error_chain(&error), "the start cannot be recorded; stopping its terminal");
                    self.stop(&terminal);
                }
                return Err(error);
            }
        };
        if let Some(terminal) = to_stop {
            tracing::info!(session_id = %launch.session_id, %terminal, "session closed while starting; stopping its terminal");
            self.stop(&terminal);
        }
        Ok(session)
    }

    fn stop(&self, terminal: &TerminalRef) {
        if let Err(error) = self.terminals.stop(terminal) {
            tracing::warn!(error = %shared::error_chain(&error), %terminal, "cannot stop the terminal of a closed session");
        }
    }

    /// Under the lock: the outcome on the session, and a terminal to stop when it was refused.
    fn record(
        &self,
        id: SessionId,
        started: Result<TerminalRef, SessionError>,
    ) -> Result<(Session, Option<TerminalRef>), SessionError> {
        let _changing = self.changes.lock();
        let mut session = self.changes.find(id)?;
        let now = self.changes.now();
        match started {
            Ok(terminal) => match session.attach_terminal(terminal.clone(), now) {
                TerminalAttachment::Attached(changed) => {
                    tracing::info!(session_id = %id, %terminal, "session running");
                    self.changes.save(session.clone())?;
                    self.changes.publish(changed);
                    Ok((session, None))
                }
                TerminalAttachment::AlreadyExited => Ok((session, None)),
                TerminalAttachment::Refused => Ok((session, Some(terminal))),
            },
            Err(error) => {
                tracing::warn!(session_id = %id, error = %shared::error_chain(&error), "session failed to start");
                let failure = match error {
                    SessionError::LaunchFailed { failure, .. } => failure,
                    other => LaunchFailure::spawn_failed(shared::error_chain(&other)),
                };
                if let Some(changed) = session.fail_launch(failure, now) {
                    self.changes.save(session.clone())?;
                    self.changes.publish(changed);
                }
                Ok((session, None))
            }
        }
    }
}
