//! `SessionClosed` (Session module) → `ForgetSessionRequests`.

use sessions::SessionEvent;
use shared::{EventSubscription, SharedError, Subscriber};

use crate::application::commands::forget_session_requests_command::ForgetSessionRequestsCommand;
use crate::application::handlers::forget_session_requests_handler::ForgetSessionRequestsHandler;

/// Runs until the bus closes.
pub(crate) fn start(
    events: EventSubscription<SessionEvent>,
    handler: ForgetSessionRequestsHandler,
) -> Result<Subscriber, SharedError> {
    events.spawn_subscriber("inbox-on-session-closed", move |event| {
        if let SessionEvent::Closed(closed) = event {
            handler.handle(ForgetSessionRequestsCommand {
                session_id: closed.session_id,
            });
        }
    })
}
