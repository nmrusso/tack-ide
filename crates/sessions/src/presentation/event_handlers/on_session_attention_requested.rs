//! `SessionAttentionRequested` → `NotifySessionAttention`. Other session events are not its
//! business.

use shared::{EventSubscription, SharedError};

use crate::application::commands::notify_session_attention_command::NotifySessionAttentionCommand;
use crate::application::handlers::notify_session_attention_handler::NotifySessionAttentionHandler;
use crate::domain::events::session_event::SessionEvent;

/// Runs on the blocking pool until the bus closes. Call inside the app's async runtime.
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: NotifySessionAttentionHandler,
) -> Result<(), SharedError> {
    events.spawn_subscriber("sessions.on-session-attention-requested", move |event| {
        let SessionEvent::AttentionRequested(requested) = event else {
            return;
        };
        let command = NotifySessionAttentionCommand {
            session_id: requested.session_id,
            reason: requested.reason,
            subagent: None,
        };
        if let Err(error) = handler.handle(command) {
            tracing::debug!(error = %shared::error_chain(&error), "no notification for a session");
        }
    })?;
    Ok(())
}
