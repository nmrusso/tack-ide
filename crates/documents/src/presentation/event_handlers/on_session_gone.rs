//! A session closed or a saved set changed (the Session module) → `ForgetGoneSessions`: either may
//! be what kept a session's documents.

use sessions::SessionEvent;
use shared::{EventSubscription, SharedError};

use crate::application::commands::forget_gone_sessions_command::ForgetGoneSessionsCommand;
use crate::application::handlers::forget_gone_sessions_handler::ForgetGoneSessionsHandler;

/// Runs until the bus closes, on the current async runtime (`NoAsyncRuntime` outside one).
pub(crate) fn start(
    sessions: EventSubscription<SessionEvent>,
    forget: ForgetGoneSessionsHandler,
) -> Result<(), SharedError> {
    sessions.spawn_subscriber("documents.on_session_gone", move |event| {
        if !matches!(
            event,
            SessionEvent::Closed(_) | SessionEvent::SetsChanged(_)
        ) {
            return;
        }
        if let Err(error) = forget.handle(ForgetGoneSessionsCommand) {
            tracing::warn!(%error, "the documents of the sessions that are gone were kept");
        }
    })?;
    Ok(())
}
