//! `SessionStatusChanged` to running → `BindProviderSession`. The handler does nothing for
//! sessions whose id is known.

use shared::{EventSubscription, SharedError};

use crate::application::commands::bind_provider_session_command::BindProviderSessionCommand;
use crate::application::handlers::bind_provider_session_handler::BindProviderSessionHandler;
use crate::domain::events::session_event::SessionEvent;

/// Runs on the blocking pool until the bus closes. Call inside the app's async runtime.
///
/// Each binding runs on a blocking task of its own: it waits for the CLI's session file (up
/// to the discovery's limit, minutes), and neither the next session event nor another
/// session's binding waits for it.
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: BindProviderSessionHandler,
) -> Result<(), SharedError> {
    events.spawn_subscriber("sessions.on-session-status-changed", move |event| {
        let SessionEvent::StatusChanged(changed) = event else {
            return;
        };
        if !changed.started_running() {
            return;
        }
        let command = BindProviderSessionCommand {
            session_id: changed.session_id,
        };
        let handler = handler.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(error) = handler.handle(command) {
                tracing::warn!(error = %shared::error_chain(&error), "cannot bind the CLI session id");
            }
        });
    })?;
    Ok(())
}
