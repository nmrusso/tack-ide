//! `TerminalExited` → `ChangeSessionStatus` (exited with its code, reported by that terminal).

use shared::{EventSubscription, SharedError};
use terminals::TerminalExited;

use crate::application::commands::change_session_status_command::ChangeSessionStatusCommand;
use crate::application::handlers::change_session_status_handler::ChangeSessionStatusHandler;
use crate::domain::types::session_status::SessionStatus;

/// Runs on the blocking pool until the bus closes. Call inside the app's async runtime.
pub(crate) fn start(
    exits: EventSubscription<TerminalExited>,
    handler: ChangeSessionStatusHandler,
) -> Result<(), SharedError> {
    exits.spawn_subscriber("sessions.on-terminal-exited", move |exit| {
        let command = ChangeSessionStatusCommand {
            session_id: exit.session_id,
            status: SessionStatus::Exited {
                code: exit.exit_code,
            },
            terminal_id: Some(exit.terminal_id.to_string()),
        };
        if let Err(error) = handler.handle(command) {
            // Terminals not started by a session (e.g. a plain shell) land here.
            tracing::debug!(error = %shared::error_chain(&error), "terminal exit not applied to a session");
        }
    })?;
    Ok(())
}
