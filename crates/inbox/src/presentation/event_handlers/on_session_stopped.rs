//! `SessionStatusChanged` (Session module) to one that no longer runs → `ForgetSessionRequests`: a
//! CLI that crashed or was killed sends no `SessionEnd`, and nobody can answer what it asked, in its
//! terminal either.

use sessions::SessionEvent;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::forget_session_requests_command::ForgetSessionRequestsCommand;
use crate::application::handlers::forget_session_requests_handler::ForgetSessionRequestsHandler;

/// Runs until the bus closes.
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: ForgetSessionRequestsHandler,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("inbox-on-session-stopped", move |event| {
        if let SessionEvent::StatusChanged(changed) = event
            && changed.stopped_running()
        {
            handler.handle(ForgetSessionRequestsCommand {
                session_id: changed.session_id,
            });
        }
    })
}
