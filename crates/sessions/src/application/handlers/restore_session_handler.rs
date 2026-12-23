use std::sync::Arc;

use crate::application::commands::restore_session_command::RestoreSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::application::ports::project_roots::ProjectRoots;
use crate::application::ports::session_output::SessionOutput;
use crate::application::services::restore_check::RestoreCheck;
use crate::application::services::session_changes::SessionChanges;
use crate::application::services::session_launcher::SessionLauncher;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Restores a session the previous run left open: its project is opened again when it is not
/// open, then its CLI session is resumed (Claude: `claude --resume <uuid>`; Codex:
/// `codex resume <id>`; a Claude session nobody wrote to starts anew with its id) in a new
/// terminal: `Running`, or `Failed` with the reason. Refused
/// with `NotRestorable` (and nothing changed) when it was not left by a previous run (or was
/// already restored), has no CLI session id, or its project's folder is gone.
///
/// Blocking (checks the folder, starts a process): async entry points run it on a blocking
/// thread, which is why it is `Clone`.
#[derive(Clone)]
pub struct RestoreSessionHandler {
    changes: SessionChanges,
    projects: Arc<dyn ProjectRoots>,
    check: RestoreCheck,
    launcher: SessionLauncher,
}

impl RestoreSessionHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        projects: Arc<dyn ProjectRoots>,
        check: RestoreCheck,
        launcher: SessionLauncher,
    ) -> Self {
        Self {
            changes,
            projects,
            check,
            launcher,
        }
    }

    pub fn handle(
        &self,
        command: RestoreSessionCommand,
        output: Arc<dyn SessionOutput>,
    ) -> Result<SessionView, SessionError> {
        let id = session_id(&command.session_id)?;
        let session = {
            let _changing = self.changes.lock();
            self.changes.find(id)?
        };
        if session.is_closed() {
            return Err(SessionError::SessionClosed(id.to_string()));
        }
        let (project, blocker) = self.check.check(&session);
        if let Some(reason) = blocker {
            return Err(SessionError::NotRestorable {
                session_id: id.to_string(),
                reason,
            });
        }
        if !project.is_open {
            let reopened = self.projects.reopen_project(&project.root)?;
            if reopened != session.project_id() {
                return Err(SessionError::ProjectNotOpen(
                    session.project_id().to_string(),
                ));
            }
            tracing::info!(session_id = %id, project_id = %reopened, "project reopened to restore a session");
        }

        let session = {
            let _changing = self.changes.lock();
            let mut session = self.changes.find(id)?;
            let changed = session.resume(self.changes.now())?;
            // An older app may have saved it without a name: it resumes with a default one.
            let renamed = session.name_if_unnamed(
                self.changes
                    .default_name(session.project_id(), session.provider()),
            );
            self.changes.save(session.clone())?;
            self.changes.publish(changed);
            if let Some(renamed) = renamed {
                self.changes.publish(renamed);
            }
            session
        };
        tracing::info!(session_id = %id, provider = %session.provider(), "session resuming");

        let launched = self
            .launcher
            .launch(&session.launch(command.cols, command.rows), output)?;
        Ok(SessionView::from(&launched))
    }
}
