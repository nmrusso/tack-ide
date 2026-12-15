//! `ProjectClosed` → `SuspendProjectSessions`.

use projects::ProjectClosed;
use shared::{EventSubscription, SharedError};

use crate::application::commands::suspend_project_sessions_command::SuspendProjectSessionsCommand;
use crate::application::handlers::suspend_project_sessions_handler::SuspendProjectSessionsHandler;

/// Runs on the blocking pool until the bus closes. Call inside the app's async runtime.
pub(crate) fn start(
    closed: EventSubscription<ProjectClosed>,
    handler: SuspendProjectSessionsHandler,
) -> Result<(), SharedError> {
    closed.spawn_subscriber("sessions.on-project-closed", move |event| {
        let command = SuspendProjectSessionsCommand {
            project_id: event.project_id.to_string(),
        };
        if let Err(error) = handler.handle(command) {
            tracing::warn!(error = %shared::error_chain(&error), "cannot suspend the sessions of a closed project");
        }
    })?;
    Ok(())
}
